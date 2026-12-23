//! # ApplicationState::ApplicationState: Air's shared state
//!
//! ## Contract
//!
//! - `Struct { Configuration, ConfigurationPath, ConfigurationUpdateLock,
//!   BindAddress, MemoryLimitMb, CPULimitPercent, DiskLimitMb, ServiceStatus,
//!   ActiveRequest, Metrics, Resources, Connection, BackgroundTask }`: the live
//!   daemon state shared through `Arc`; the configuration, the effective bind
//!   address and the three resource caps are `RwLock`-guarded, maps are
//!   `BBTreeMap`, metrics and resources are `RwLock`-guarded,
//!   `UpdateConfiguration` serializes through a `Mutex`, background handles sit
//!   behind a `Mutex<Vec<...>>`, and `RestartNotify` carries the restart
//!   request from the gRPC service to `RunDaemon`.
//! - `New(Configuration: Arc<AirConfig>) -> Result<Self>`: seeds zeroed metrics
//!   and resources, empty maps and the six service names in `Starting` state.
//! - `RegisterConnection`: refuses empty IDs, protocol version 0, duplicate
//!   connection IDs and more than 10 Mountain connections per client
//!   (mechanism: `Result`, `AirError::Configuration`/`ResourceLimit`).
//! - `UpdateHeartbeat`, `RemoveConnection`, `UpdateRequestStatus`,
//!   `UpdateServiceStatus`, `UpdateConfiguration` and `SetResourceLimits`
//!   refuse empty required strings and out-of-range values (mechanism:
//!   `Result`, `AirError::Configuration`/`ResourceLimit`).
//! - `StopAllBackgroundTasks`: aborts and drains every stored `JoinHandle`;
//!   `RegisterBackgroundTask` stores handles so they can be aborted.
//! - `GetBindAddress`/`SetBindAddress`: read and record the effective gRPC bind
//!   address the server bound.
//! - `MUST` advance request counters only in `UpdateMetrics`; the counters
//!   start at zero.
//!
//! ## Limits
//!
//! - No cross-map transaction: a reader scanning one map sees a consistent map,
//!   not a snapshot across maps.
//! - `GetNextMountainConnection` returns the first active Mountain entry, not a
//!   round-robin choice.
//! - `UpdateConfiguration` validates the patched configuration through
//!   `ConfigurationManager::ImportFromJSON`, persists it through
//!   `ConfigurationManager::SaveConfiguration` (to the explicit `--Config` path
//!   when one was recorded, else the default config path) and swaps the live
//!   configuration so later `GetConfiguration` calls and service reads observe
//!   it. `SetResourceLimits` stores the supplied caps (`None` leaves the
//!   existing cap unchanged) and `CheckResourceLimits` compares those caps
//!   against the last sampled resource usage.
//! - `ReplaceConfiguration` validates a configuration loaded by the hot-reload
//!   manager through `ConfigurationManager::ImportFromJSON` and swaps it into
//!   the live state without writing the file (the hot-reload manager already
//!   read the changed file).
//! - `UpdateConfiguration` stores a changed `grpc.bind_address`, and the
//!   daemon's startup bind selection uses `--Bind` when given, else the
//!   configured `gRPC.BindAddress`, else `DefaultBindAddress`; the running gRPC
//!   listener is not rebound, so a bind-address change takes effect on restart.
//!   `BindAddress` records the address the server actually bound and is what
//!   the gRPC health probe uses. Limits are checked only when a caller asks
//!   `CheckResourceLimits`; no background task samples or enforces them.
//! - The downloader re-reads the live `Downloader` section for its cache
//!   directory, HTTP timeout and per-download retry/timeout settings; the
//!   updater re-reads `Updates.Channel` and the check interval; the
//!   authentication service re-reads `Authentication.CredentialsPath` before
//!   credentials operations. Logging, the update cache/staging directories and
//!   the downloader concurrency limiter still use their startup values.
//! - `UpdateResourceUsage` samples memory and CPU only (CPU sampling sleeps one
//!   second) and leaves disk and network figures unchanged.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use tokio::sync::{Mutex, Notify, RwLock};
use systemstat::{Platform, System};

use crate::{
	AirError,
	ApplicationState::{
		ConnectionHealthReport::Struct as ConnectionHealthReport,
		ConnectionInfo::Struct as ConnectionInfo,
		ConnectionType::Enum as ConnectionType,
		PerformanceMetrics::Struct as PerformanceMetrics,
		RequestState::Enum as RequestState,
		RequestStatus::Struct as RequestStatus,
		ResourceUsage::Struct as ResourceUsage,
		ServiceStatus::Enum as ServiceStatus,
	},
	Configuration::{
		AirConfiguration::Struct as AirConfig,
		ConfigurationManager,
	},
	Result,
	Utility,
	dev_log,
};

/// Application state structure
#[derive(Debug)]
pub struct Struct {
	/// Live configuration; `UpdateConfiguration` replaces the stored value.
	pub Configuration:Arc<RwLock<AirConfig>>,

	/// Explicit configuration file path from `--Config`, when one was
	/// supplied.
	pub ConfigurationPath:Arc<RwLock<Option<String>>>,

	/// Serializes `UpdateConfiguration` read-modify-write cycles.
	pub ConfigurationUpdateLock:Arc<Mutex<()>>,

	/// Effective gRPC bind address the server actually bound.
	pub BindAddress:Arc<RwLock<String>>,

	/// Configured memory cap in MB; `None` means unlimited.
	pub MemoryLimitMb:Arc<RwLock<Option<u64>>>,

	/// Configured CPU cap as a percentage; `None` means unlimited.
	pub CPULimitPercent:Arc<RwLock<Option<f64>>>,

	/// Configured disk cap in MB; `None` means unlimited.
	pub DiskLimitMb:Arc<RwLock<Option<u64>>>,

	/// Service status tracking
	pub ServiceStatus:Arc<BBTreeMap<String, ServiceStatus>>,

	/// Active request tracking
	pub ActiveRequest:Arc<BBTreeMap<String, RequestStatus>>,

	/// Performance metrics
	pub Metrics:Arc<RwLock<PerformanceMetrics>>,

	/// Resource usage tracking
	pub Resources:Arc<RwLock<ResourceUsage>>,

	/// Connection tracking for Mountain clients
	pub Connection:Arc<BBTreeMap<String, ConnectionInfo>>,

	/// Background task management
	pub BackgroundTask:Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>,

	/// Restart request signalled by the gRPC `restart` handler and awaited by
	/// `RunDaemon` after the graceful shutdown sequence.
	pub RestartNotify:Arc<Notify>,
}

impl Struct {
	/// Create a new ApplicationState instance
	pub async fn New(Configuration:Arc<AirConfig>) -> Result<Self> {
		let State = Self {
			ActiveRequest:Arc::new(BBTreeMap::new()),

			BackgroundTask:Arc::new(Mutex::new(Vec::new())),

			Configuration:Arc::new(RwLock::new(Configuration.as_ref().clone())),

			ConfigurationPath:Arc::new(RwLock::new(None)),

			ConfigurationUpdateLock:Arc::new(Mutex::new(())),

			BindAddress:Arc::new(RwLock::new(
				Configuration.as_ref().gRPC.BindAddress.clone(),
			)),

			CPULimitPercent:Arc::new(RwLock::new(None)),

			Connection:Arc::new(BBTreeMap::new()),

			DiskLimitMb:Arc::new(RwLock::new(None)),

			MemoryLimitMb:Arc::new(RwLock::new(None)),

			Metrics:Arc::new(RwLock::new(PerformanceMetrics {
				AverageResponseTime:0.0,
				FailedRequest:0,
				LastUpdated:Utility::CurrentTimestamp(),
				SuccessfulRequest:0,
				TotalRequest:0,
				UptimeSeconds:0,
			})),

			Resources:Arc::new(RwLock::new(ResourceUsage {
				CPUUsagePercent:0.0,
				DiskUsageMb:0.0,
				LastUpdated:Utility::CurrentTimestamp(),
				MemoryUsageMb:0.0,
				NetworkUsageMbps:0.0,
			})),

			RestartNotify:Arc::new(Notify::new()),

			ServiceStatus:Arc::new(BBTreeMap::new()),
		};

		// Initialize service status
		State.InitializeServiceStatus().await?;

		Ok(State)
	}

	/// Initialize service status tracking
	async fn InitializeServiceStatus(&self) -> Result<()> {
		for Name in [
			"authentication",
			"updates",
			"downloader",
			"indexing",
			"grpc",
			"connections",
		] {
			let _ = self
				.ServiceStatus
				.insert(Name.to_string(), ServiceStatus::Starting);
		}

		Ok(())
	}

	/// Register a new connection after validating its IDs and protocol version.
	///
	/// Enforces a limit of 10 Mountain connections per client.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty connection or client ID,
	/// protocol version 0 or a duplicate connection ID, and
	/// `AirError::ResourceLimit` when a Mountain client exceeds 10 connections.
	pub async fn RegisterConnection(
		&self,

		ConnectionID:String,

		ClientID:String,

		ClientVersion:String,

		ProtocolVersion:u32,

		ConnectionType:ConnectionType,
	) -> Result<()> {
		// Validate connection ID
		if ConnectionID.is_empty() {
			return Err(AirError::Configuration(
				"Connection ID cannot be empty".to_string(),
			));
		}

		// Validate client ID
		if ClientID.is_empty() {
			return Err(AirError::Configuration(
				"Client ID cannot be empty".to_string(),
			));
		}

		// Validate protocol version
		if ProtocolVersion == 0 {
			return Err(AirError::Configuration(
				"Protocol version must be greater than 0".to_string(),
			));
		}

		// Check for duplicate connections
		if self.Connection.contains_key(&ConnectionID) {
			return Err(AirError::Configuration(format!(
				"Connection {} already exists",
				ConnectionID
			)));
		}

		// Enforce the per-client connection limit for Mountain peers.
		if matches!(
			ConnectionType,
			ConnectionType::MountainMain | ConnectionType::MountainWorker
		) {
			// Check if client has too many connections
			let mut ClientConnCount = 0usize;

			let _ = self.Connection.scan::<String, ()>(.., |_, c| {
				if c.ClientID == ClientID
					&& matches!(
						c.ConnectionType,
						ConnectionType::MountainMain
							| ConnectionType::MountainWorker
					) {
					ClientConnCount += 1;
				}

				std::ops::ControlFlow::Continue(())
			});

			const MaxConnPerClient:usize = 10;

			if ClientConnCount >= MaxConnPerClient {
				return Err(AirError::ResourceLimit(format!(
					"Client {} exceeds maximum connection limit ({})",
					ClientID, MaxConnPerClient
				)));
			}
		}

		let _ = self.Connection.insert(
			ConnectionID.clone(),
			ConnectionInfo {
				ClientID:ClientID.clone(),
				ClientVersion,
				ConnectionID:ConnectionID.clone(),
				ConnectionType:ConnectionType.clone(),
				IsActive:true,
				LastHeartbeat:Utility::CurrentTimestamp(),
				ProtocolVersion,
			},
		);

		dev_log!(
			"lifecycle",
			"Connection registered: {} - {} ({:?})",
			ConnectionID,
			ClientID,
			ConnectionType
		);

		Ok(())
	}

	/// Update a connection heartbeat and log a warning for gaps over 120 s.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty connection ID and
	/// `AirError::Internal` when the connection is unknown.
	pub async fn UpdateHeartbeat(&self, ConnectionID:&str) -> Result<()> {
		if ConnectionID.is_empty() {
			return Err(AirError::Configuration(
				"Connection ID cannot be empty".to_string(),
			));
		}

		let CurrentTime = Utility::CurrentTimestamp();

		// 2 minutes
		const MaxHeartbeatInterval:u64 = 120000;

		let mut ClientID = String::new();

		if self
			.Connection
			.update(ConnectionID, |_, Connection| {
				ClientID = Connection.ClientID.clone();

				// Validate heartbeat timing
				if CurrentTime - Connection.LastHeartbeat > MaxHeartbeatInterval
				{
					dev_log!(
						"lifecycle",
						"warn: Long heartbeat interval for connection {}: {}ms",
						ConnectionID,
						CurrentTime - Connection.LastHeartbeat
					);
				}

				Connection.LastHeartbeat = CurrentTime;

				Connection.IsActive = true;
			})
			.is_none()
		{
			return Err(AirError::Internal(format!(
				"Connection {} not found",
				ConnectionID
			)));
		}

		dev_log!(
			"lifecycle",
			"Heartbeat updated for connection: {} (client: {})",
			ConnectionID,
			ClientID
		);

		Ok(())
	}

	/// Remove a connection and log the removal.
	///
	/// An unknown connection ID logs a warning and still returns `Ok(())`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty connection ID.
	pub async fn RemoveConnection(&self, ConnectionID:&str) -> Result<()> {
		if ConnectionID.is_empty() {
			return Err(AirError::Configuration(
				"Connection ID cannot be empty".to_string(),
			));
		}

		match self.Connection.remove(ConnectionID) {
			Some(Connection) => {
				dev_log!(
					"lifecycle",
					"Connection removed: {} (client: {}, type: {:?})",
					ConnectionID,
					Connection.ClientID,
					Connection.ConnectionType
				);

				// ConnectionInfo holds only plain data; dropping the map
				// entry is the cleanup.
			},

			None => {
				dev_log!(
					"lifecycle",
					"warn: Attempted to remove non-existent connection: {}",
					ConnectionID
				);
			},
		}

		Ok(())
	}

	/// Count active connections.
	pub async fn GetActiveConnectionCount(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.Connection.scan::<String, ()>(.., |_, c| {
			if c.IsActive {
				Count += 1;
			}

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Get connection count by type
	pub async fn GetConnectionCountByType(
		&self,

		ConnectionType:ConnectionType,
	) -> usize {
		let mut Count = 0usize;

		let _ = self.Connection.scan::<String, ()>(.., |_, c| {
			if c.ConnectionType == ConnectionType && c.IsActive {
				Count += 1;
			}

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Get connections by type, including inactive entries.
	pub async fn GetConnectionsByType(
		&self,

		ConnectionType:ConnectionType,
	) -> Vec<ConnectionInfo> {
		self.Connection
			.range_cloned::<String, _>(..)
			.map(|(_, c)| c)
			.filter(|c| c.ConnectionType == ConnectionType)
			.collect()
	}

	/// Get the first active Mountain connection.
	///
	/// Returns the first matching entry rather than a round-robin choice.
	///
	/// # Errors
	///
	/// Returns `AirError::ServiceUnavailable` when no active Mountain
	/// connection exists.
	pub async fn GetNextMountainConnection(&self) -> Result<ConnectionInfo> {
		let MountainConnection:Vec<ConnectionInfo> = self
			.Connection
			.range_cloned::<String, _>(..)
			.map(|(_, c)| c)
			.filter(|c| {
				matches!(
					c.ConnectionType,
					ConnectionType::MountainMain
						| ConnectionType::MountainWorker
				) && c.IsActive
			})
			.collect();

		if MountainConnection.is_empty() {
			return Err(AirError::ServiceUnavailable(
				"No active Mountain connections available".to_string(),
			));
		}

		// Selects the first active Mountain connection; no round-robin state
		// is kept. Load, latency, health and least-busy strategies are not
		// implemented.
		let Selected = MountainConnection[0].clone();

		Ok(Selected)
	}

	/// Clean up stale connections and return how many were removed.
	///
	/// Removes connections whose last heartbeat is older than
	/// `TimeoutSeconds` seconds.
	pub async fn CleanupStaleConnections(
		&self,

		TimeoutSeconds:u64,
	) -> Result<usize> {
		let CurrentTime = Utility::CurrentTimestamp();

		let TimeoutMs = TimeoutSeconds * 1000;

		let mut RemovedCount = 0;

		let mut RemovedByType:HashMap<String, usize> = HashMap::new();

		let mut Stale:Vec<String> = Vec::new();

		let _ = self.Connection.scan::<String, ()>(.., |ID, Connection| {
			if CurrentTime - Connection.LastHeartbeat > TimeoutMs {
				dev_log!(
					"lifecycle",
					"warn: Removing stale connection: {} - {} ({:?}) - idle: \
					 {}ms",
					ID,
					Connection.ClientID,
					Connection.ConnectionType,
					CurrentTime - Connection.LastHeartbeat
				);

				*RemovedByType
					.entry(format!("{:?}", Connection.ConnectionType))
					.or_insert(0) += 1;

				RemovedCount += 1;

				Stale.push(ID.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for ID in Stale {
			self.Connection.remove(&ID);
		}

		if RemovedCount > 0 {
			dev_log!(
				"lifecycle",
				"Cleaned up {} stale connections",
				RemovedCount
			);

			for (ConnType, Count) in RemovedByType {
				dev_log!(
					"lifecycle",
					"  - {} connections: {}",
					ConnType,
					Count
				);
			}
		}

		Ok(RemovedCount)
	}

	/// Register background task with tracking
	pub async fn RegisterBackgroundTask(
		&self,

		TaskItem:tokio::task::JoinHandle<()>,
	) -> Result<()> {
		let mut BackgroundTask = self.BackgroundTask.lock().await;

		BackgroundTask.push(TaskItem);

		dev_log!(
			"lifecycle",
			"Background task registered. Total tasks: {}",
			BackgroundTask.len()
		);

		Ok(())
	}

	/// Abort and drain all registered background tasks.
	pub async fn StopAllBackgroundTasks(&self) -> Result<()> {
		let mut BackgroundTask = self.BackgroundTask.lock().await;

		let TaskCount = BackgroundTask.len();

		dev_log!("lifecycle", "Stopping {} background tasks", TaskCount);

		// Abort all tasks
		for TaskItem in BackgroundTask.drain(..) {
			TaskItem.abort();
		}

		dev_log!("lifecycle", "Stopped all {} background tasks", TaskCount);

		Ok(())
	}

	/// Update service status after validating the service name.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty service name.
	pub async fn UpdateServiceStatus(
		&self,

		Service:&str,

		Status:ServiceStatus,
	) -> Result<()> {
		if Service.is_empty() {
			return Err(AirError::Configuration(
				"Service name cannot be empty".to_string(),
			));
		}

		let StatusClone = Status.clone();

		let _ = self.ServiceStatus.insert(Service.to_string(), Status);

		dev_log!(
			"lifecycle",
			"Service status updated: {} -> {:?}",
			Service,
			StatusClone
		);

		Ok(())
	}

	/// Get service status
	pub async fn GetServiceStatus(
		&self,

		Service:&str,
	) -> Option<ServiceStatus> {
		self.ServiceStatus.get_cloned(Service)
	}

	/// Get all service statuses
	pub async fn GetAllServiceStatuses(
		&self,
	) -> HashMap<String, ServiceStatus> {
		self.ServiceStatus.range_cloned::<String, _>(..).collect()
	}

	/// Register a new request in `Pending` state after validating its IDs.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty request ID or service
	/// name, or a duplicate request ID.
	pub async fn RegisterRequest(
		&self,

		RequestID:String,

		Service:String,
	) -> Result<()> {
		if RequestID.is_empty() {
			return Err(AirError::Configuration(
				"Request ID cannot be empty".to_string(),
			));
		}

		if Service.is_empty() {
			return Err(AirError::Configuration(
				"Service name cannot be empty".to_string(),
			));
		}

		// Check for duplicate request IDs
		if self.ActiveRequest.contains_key(&RequestID) {
			return Err(AirError::Configuration(format!(
				"Request {} already exists",
				RequestID
			)));
		}

		let _ = self.ActiveRequest.insert(
			RequestID.clone(),
			RequestStatus {
				Progress:None,
				RequestID:RequestID.clone(),
				Service,
				StartedAt:Utility::CurrentTimestamp(),
				Status:RequestState::Pending,
			},
		);

		dev_log!("lifecycle", "Request registered: {}", RequestID);

		Ok(())
	}

	/// Update a request's state and optional progress.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty request ID or a progress
	/// value outside `0.0..=1.0`, and `AirError::Internal` for an unknown
	/// request ID.
	pub async fn UpdateRequestStatus(
		&self,

		RequestID:&str,

		Status:RequestState,

		Progress:Option<f32>,
	) -> Result<()> {
		if RequestID.is_empty() {
			return Err(AirError::Configuration(
				"Request ID cannot be empty".to_string(),
			));
		}

		// Validate progress value
		match Progress {
			Some(p) => {
				let Invalid = AirError::Configuration(
					"Progress must be between 0.0 and 1.0".to_string(),
				);

				A!(Guard((0.0..=1.0).contains(&p), Invalid));
			},

			None => {},
		}

		if self
			.ActiveRequest
			.update(RequestID, |_, Request| {
				Request.Status = Status;

				Request.Progress = Progress;
			})
			.is_none()
		{
			return Err(AirError::Internal(format!(
				"Request {} not found",
				RequestID
			)));
		}

		Ok(())
	}

	/// Remove a tracked request.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty request ID.
	pub async fn RemoveRequest(&self, RequestID:&str) -> Result<()> {
		if RequestID.is_empty() {
			return Err(AirError::Configuration(
				"Request ID cannot be empty".to_string(),
			));
		}

		if self.ActiveRequest.remove(RequestID).is_some() {
			dev_log!("lifecycle", "Request removed: {}", RequestID);
		}

		Ok(())
	}

	/// Update request counters and the exponential-moving-average response
	/// time.
	pub async fn UpdateMetrics(
		&self,

		Success:bool,

		ResponseTime:u64,
	) -> Result<()> {
		let mut Metrics = self.Metrics.write().await;

		Metrics.TotalRequest += 1;

		if Success {
			Metrics.SuccessfulRequest += 1;
		} else {
			Metrics.FailedRequest += 1;
		}

		// Update average response time using exponential moving average
		// Smoothing factor
		let Alpha = 0.1;

		Metrics.AverageResponseTime = Alpha * (ResponseTime as f64)
			+ (1.0 - Alpha) * Metrics.AverageResponseTime;

		Metrics.LastUpdated = Utility::CurrentTimestamp();

		Ok(())
	}

	/// Update memory and CPU usage from a fresh system sample.
	///
	/// CPU sampling sleeps one second; disk and network figures are left
	/// unchanged, and a failed sample logs a warning and stores `0.0`.
	pub async fn UpdateResourceUsage(&self) -> Result<()> {
		let Sys = System::new();

		// Memory usage - collect outside lock
		let MemoryUsage = match Sys.memory() {
			Ok(Memory) => {
				(Memory.total.as_u64() - Memory.free.as_u64()) as f64
					/ 1024.0
					/ 1024.0
			},

			Err(_) => {
				dev_log!("lifecycle", "warn: Failed to get memory usage");

				0.0
			},
		};

		// CPU usage - requires sampling, do this outside lock
		let CPUUsage = match Sys.cpu_load_aggregate() {
			Ok(CPU) => {
				tokio::time::sleep(std::time::Duration::from_secs(1)).await;

				match CPU.done() {
					Ok(CPU) => {
						(CPU.user + CPU.nice + CPU.system) as f64 * 100.0
					},

					Err(_) => {
						dev_log!(
							"lifecycle",
							"warn: Failed to get CPU usage after sampling"
						);

						0.0
					},
				}
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"warn: Failed to start CPU load sampling"
				);

				0.0
			},
		};

		// Update state with collected metrics
		let mut Resources = self.Resources.write().await;

		Resources.MemoryUsageMb = MemoryUsage;

		Resources.CPUUsagePercent = CPUUsage;

		Resources.LastUpdated = Utility::CurrentTimestamp();

		Ok(())
	}

	/// Get performance metrics
	pub async fn GetMetrics(&self) -> PerformanceMetrics {
		self.Metrics.read().await.clone()
	}

	/// Get resource usage
	pub async fn GetResourceUsage(&self) -> ResourceUsage {
		self.Resources.read().await.clone()
	}

	/// Get active request count
	pub async fn GetActiveRequestCount(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveRequest.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Check if a request is cancelled
	pub async fn IsRequestCancelled(&self, RequestID:&str) -> bool {
		self.ActiveRequest
			.read(RequestID, |_, Request| {
				matches!(Request.Status, RequestState::Cancelled)
			})
			.unwrap_or(false)
	}

	/// Get current configuration
	pub async fn GetConfiguration(&self) -> Arc<AirConfig> {
		Arc::new(self.Configuration.read().await.clone())
	}

	/// Record the configuration file path the daemon was started with.
	///
	/// `None` makes `UpdateConfiguration` persist to the default config path.
	pub async fn SetConfigurationPath(&self, Path:Option<String>) {
		*self.ConfigurationPath.write().await = Path;
	}

	/// Return the effective gRPC bind address the server bound.
	pub async fn GetBindAddress(&self) -> String {
		self.BindAddress.read().await.clone()
	}

	/// Record the effective gRPC bind address the server bound.
	pub async fn SetBindAddress(&self, Address:String) {
		*self.BindAddress.write().await = Address;
	}

	/// Signal the daemon loop that a restart was requested.
	pub fn RequestRestart(&self) { self.RestartNotify.notify_one(); }

	/// Wait until `RequestRestart` is called.
	pub async fn WaitForRestartRequest(&self) {
		self.RestartNotify.notified().await;
	}

	/// Apply a configuration section update.
	///
	/// The updates are applied to a copy of the live configuration, validated
	/// through `ConfigurationManager::ImportFromJSON`, persisted with
	/// `ConfigurationManager::SaveConfiguration` and then swapped into the live
	/// configuration.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty section, empty updates
	/// or an unknown section name, an unknown key, a value that does not parse
	/// as the key's type, a configuration that fails validation, or a
	/// persistence failure.
	pub async fn UpdateConfiguration(
		&self,

		Section:String,

		Updates:std::collections::HashMap<String, String>,
	) -> Result<()> {
		dev_log!(
			"lifecycle",
			"[ApplicationState] Updating configuration section: {}",
			Section
		);

		// Validate section
		if Section.is_empty() {
			return Err(AirError::Configuration(
				"Configuration section cannot be empty".to_string(),
			));
		}

		// Validate updates
		if Updates.is_empty() {
			return Err(AirError::Configuration(
				"Configuration updates cannot be empty".to_string(),
			));
		}

		if ![
			"grpc",
			"authentication",
			"updates",
			"downloader",
			"indexing",
			"logging",
			"performance",
		]
		.contains(&Section.as_str())
		{
			return Err(AirError::Configuration(format!(
				"Unknown configuration section: {}",
				Section
			)));
		}

		let _UpdateGuard = self.ConfigurationUpdateLock.lock().await;

		let mut Config = (*self.GetConfiguration().await).clone();

		Self::ApplyConfigurationUpdates(&mut Config, &Section, &Updates)?;

		let JSON = serde_json::to_string(&Config).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize configuration for validation: {}",
				e
			))
		})?;

		let Validated = ConfigurationManager::ImportFromJSON(&JSON)?;

		let ConfigPath = self
			.ConfigurationPath
			.read()
			.await
			.clone()
			.filter(|Path| !Path.is_empty());

		let Manager = ConfigurationManager::New(ConfigPath)?;

		Manager.SaveConfiguration(&Validated).await?;

		*self.Configuration.write().await = Validated;

		dev_log!(
			"lifecycle",
			"Configuration section '{}' updated with {} key(s)",
			Section,
			Updates.len()
		);

		Ok(())
	}

	/// Swap in a configuration that the hot-reload manager already read from
	/// disk.
	///
	/// The configuration is validated through
	/// `ConfigurationManager::ImportFromJSON`; the file is not written again
	/// because the hot-reload manager observed the change on disk.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation or validation
	/// fails.
	pub async fn ReplaceConfiguration(
		&self,

		NewConfig:AirConfig,
	) -> Result<()> {
		let _UpdateGuard = self.ConfigurationUpdateLock.lock().await;

		let JSON = serde_json::to_string(&NewConfig).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize reloaded configuration: {}",
				e
			))
		})?;

		let Validated = ConfigurationManager::ImportFromJSON(&JSON)?;

		*self.Configuration.write().await = Validated;

		Ok(())
	}

	/// Apply `Updates` to `Config` for `Section`; unknown keys and malformed
	/// values are refused with `AirError::Configuration`.
	fn ApplyConfigurationUpdates(
		Config:&mut AirConfig,

		Section:&str,

		Updates:&std::collections::HashMap<String, String>,
	) -> Result<()> {
		for (Key, Value) in Updates {
			match Section {
				"grpc" => {
					match Key.as_str() {
						"bind_address" => {
							Config.gRPC.BindAddress = Value.clone();
						},

						"max_connections" => {
							Config.gRPC.MaxConnections =
								Self::ParseU32(Key, Value)?;
						},

						"request_timeout_secs" => {
							Config.gRPC.RequestTimeoutSecs =
								Self::ParseU64(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"authentication" => {
					match Key.as_str() {
						"enabled" => {
							Config.Authentication.Enabled =
								Self::ParseBool(Key, Value)?;
						},

						"credentials_path" => {
							Config.Authentication.CredentialsPath =
								Value.clone();
						},

						"token_expiration_hours" => {
							Config.Authentication.TokenExpirationHours =
								Self::ParseU32(Key, Value)?;
						},

						"max_sessions" => {
							Config.Authentication.MaxSessions =
								Self::ParseU32(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"updates" => {
					match Key.as_str() {
						"enabled" => {
							Config.Updates.Enabled =
								Self::ParseBool(Key, Value)?;
						},

						"check_interval_hours" => {
							Config.Updates.CheckIntervalHours =
								Self::ParseU32(Key, Value)?;
						},

						"update_server_url" => {
							Config.Updates.UpdateServerURL = Value.clone();
						},

						"auto_download" => {
							Config.Updates.AutoDownload =
								Self::ParseBool(Key, Value)?;
						},

						"auto_install" => {
							Config.Updates.AutoInstall =
								Self::ParseBool(Key, Value)?;
						},

						"channel" => {
							Config.Updates.Channel = Value.clone();
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"downloader" => {
					match Key.as_str() {
						"enabled" => {
							Config.Downloader.Enabled =
								Self::ParseBool(Key, Value)?;
						},

						"max_concurrent_downloads" => {
							Config.Downloader.MaxConcurrentDownloads =
								Self::ParseU32(Key, Value)?;
						},

						"download_timeout_secs" => {
							Config.Downloader.DownloadTimeoutSecs =
								Self::ParseU64(Key, Value)?;
						},

						"max_retries" => {
							Config.Downloader.MaxRetries =
								Self::ParseU32(Key, Value)?;
						},

						"cache_directory" => {
							Config.Downloader.CacheDirectory = Value.clone();
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"indexing" => {
					match Key.as_str() {
						"enabled" => {
							Config.Indexing.Enabled =
								Self::ParseBool(Key, Value)?;
						},

						"max_file_size_mb" => {
							Config.Indexing.MaxFileSizeMb =
								Self::ParseU32(Key, Value)?;
						},

						"file_types" => {
							let FileTypes:Vec<String> = Value
								.split(',')
								.map(|Each| Each.trim().to_string())
								.filter(|Each| !Each.is_empty())
								.collect();

							if FileTypes.is_empty() {
								return Err(AirError::Configuration(format!(
									"Invalid value for '{}': at least one file \
								 type is required",
									Key
								)));
							}

							Config.Indexing.FileTypes = FileTypes;
						},

						"update_interval_minutes" => {
							Config.Indexing.UpdateIntervalMinutes =
								Self::ParseU32(Key, Value)?;
						},

						"index_directory" => {
							Config.Indexing.IndexDirectory = Value.clone();
						},

						"max_parallel_indexing" => {
							Config.Indexing.MaxParallelIndexing =
								Self::ParseU32(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"logging" => {
					match Key.as_str() {
						"level" => {
							Config.Logging.Level = Value.clone();
						},

						"file_path" => {
							Config.Logging.FilePath = if Value.is_empty() {
								None
							} else {
								Some(Value.clone())
							};
						},

						"console_enabled" => {
							Config.Logging.ConsoleEnabled =
								Self::ParseBool(Key, Value)?;
						},

						"max_file_size_mb" => {
							Config.Logging.MaxFileSizeMb =
								Self::ParseU32(Key, Value)?;
						},

						"max_files" => {
							Config.Logging.MaxFiles =
								Self::ParseU32(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"performance" => {
					match Key.as_str() {
						"memory_limit_mb" => {
							Config.Performance.MemoryLimitMb =
								Self::ParseU32(Key, Value)?;
						},

						"cpu_limit_percent" => {
							Config.Performance.CPULimitPercent =
								Self::ParseU32(Key, Value)?;
						},

						"disk_limit_mb" => {
							Config.Performance.DiskLimitMb =
								Self::ParseU32(Key, Value)?;
						},

						"background_task_interval_secs" => {
							Config.Performance.BackgroundTaskIntervalSecs =
								Self::ParseU64(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				_ => {
					return Err(AirError::Configuration(format!(
						"Unknown configuration section: {}",
						Section
					)));
				},
			}
		}

		Ok(())
	}

	/// Build the error for a key the section does not define.
	fn UnknownKey(Section:&str, Key:&str) -> AirError {
		AirError::Configuration(format!(
			"Unknown configuration key '{}' for section '{}'",
			Key, Section
		))
	}

	/// Parse a boolean (`true`/`false`, `1`/`0`, `yes`/`no`, `on`/`off`).
	fn ParseBool(Key:&str, Value:&str) -> Result<bool> {
		match Value.to_ascii_lowercase().as_str() {
			"true" | "1" | "yes" | "on" => Ok(true),

			"false" | "0" | "no" | "off" => Ok(false),

			_ => {
				Err(AirError::Configuration(format!(
					"Invalid boolean value '{}' for '{}'",
					Value, Key
				)))
			},
		}
	}

	/// Parse an unsigned 32-bit integer.
	fn ParseU32(Key:&str, Value:&str) -> Result<u32> {
		Value.parse::<u32>().map_err(|e| {
			AirError::Configuration(format!(
				"Invalid integer value '{}' for '{}': {}",
				Value, Key, e
			))
		})
	}

	/// Parse an unsigned 64-bit integer.
	fn ParseU64(Key:&str, Value:&str) -> Result<u64> {
		Value.parse::<u64>().map_err(|e| {
			AirError::Configuration(format!(
				"Invalid integer value '{}' for '{}': {}",
				Value, Key, e
			))
		})
	}

	/// Validate and store resource limits.
	///
	/// Each `Some` value replaces the stored cap; `None` leaves the existing
	/// cap unchanged.
	///
	/// # Errors
	///
	/// Returns `AirError::ResourceLimit` for a CPU percentage outside
	/// `0.0..=100.0`, or a zero memory or disk limit.
	pub async fn SetResourceLimits(
		&self,

		MemoryLimitMb:Option<u64>,

		CPULimitPercent:Option<f64>,

		DiskLimitMb:Option<u64>,
	) -> Result<()> {
		dev_log!(
			"lifecycle",
			"[ApplicationState] Setting resource limits memory={:?}, \
			 CPU={:?}, disk={:?}",
			MemoryLimitMb,
			CPULimitPercent,
			DiskLimitMb
		);

		// Validate CPU limit
		match CPULimitPercent {
			Some(CPU) => {
				let Invalid = AirError::ResourceLimit(
					"CPU limit must be between 0 and 100".to_string(),
				);

				A!(Guard((0.0..=100.0).contains(&CPU), Invalid));
			},

			None => {},
		}

		// Validate memory limit
		match MemoryLimitMb {
			Some(Memory) => {
				if Memory == 0 {
					return Err(AirError::ResourceLimit(
						"Memory limit must be greater than 0".to_string(),
					));
				}
			},

			None => {},
		}

		// Validate disk limit
		match DiskLimitMb {
			Some(Disk) => {
				if Disk == 0 {
					return Err(AirError::ResourceLimit(
						"Disk limit must be greater than 0".to_string(),
					));
				}
			},

			None => {},
		}

		if let Some(MemoryLimitMb) = MemoryLimitMb {
			*self.MemoryLimitMb.write().await = Some(MemoryLimitMb);

			dev_log!("lifecycle", "Memory limit set: {} MB", MemoryLimitMb);
		}

		if let Some(CPULimitPercent) = CPULimitPercent {
			*self.CPULimitPercent.write().await = Some(CPULimitPercent);

			dev_log!("lifecycle", "CPU limit set: {}%", CPULimitPercent);
		}

		if let Some(DiskLimitMb) = DiskLimitMb {
			*self.DiskLimitMb.write().await = Some(DiskLimitMb);

			dev_log!("lifecycle", "Disk limit set: {} MB", DiskLimitMb);
		}

		Ok(())
	}

	/// Check whether the stored resource caps are exceeded by the last sampled
	/// resource usage.
	///
	/// Returns `Ok(true)` when any stored cap is exceeded and `Ok(false)` when
	/// all caps are absent or satisfied.
	pub async fn CheckResourceLimits(&self) -> Result<bool> {
		let Resources = self.Resources.read().await.clone();

		let MemoryLimitMb = *self.MemoryLimitMb.read().await;

		if let Some(Limit) = MemoryLimitMb {
			if Resources.MemoryUsageMb > Limit as f64 {
				return Ok(true);
			}
		}

		let CPULimitPercent = *self.CPULimitPercent.read().await;

		if let Some(Limit) = CPULimitPercent {
			if Resources.CPUUsagePercent > Limit {
				return Ok(true);
			}
		}

		let DiskLimitMb = *self.DiskLimitMb.read().await;

		if let Some(Limit) = DiskLimitMb {
			if Resources.DiskUsageMb > Limit as f64 {
				return Ok(true);
			}
		}

		Ok(false)
	}

	/// Build a connection health report from the current connection table.
	///
	/// Connections with a heartbeat older than 120 s count as stale; active
	/// non-stale connections count as healthy; every entry counts in the
	/// total and in `ConnectionByType`.
	pub async fn GetConnectionHealthReport(&self) -> ConnectionHealthReport {
		let CurrentTime = Utility::CurrentTimestamp();

		let mut Healthy = 0;

		let mut Stale = 0;

		let mut ByType:HashMap<String, usize> = HashMap::new();

		let mut Total = 0usize;

		let _ = self.Connection.scan::<String, ()>(.., |_, ConnectionItem| {
			Total += 1;

			// 2 minutes
			let IsStale = CurrentTime - ConnectionItem.LastHeartbeat > 120000;

			if IsStale {
				Stale += 1;
			} else if ConnectionItem.IsActive {
				Healthy += 1;
			}

			*ByType
				.entry(format!("{:?}", ConnectionItem.ConnectionType))
				.or_insert(0) += 1;

			std::ops::ControlFlow::Continue(())
		});

		ConnectionHealthReport {
			ConnectionByType:ByType,

			HealthyConnection:Healthy,

			LastChecked:CurrentTime,

			StaleConnection:Stale,

			TotalConnection:Total,
		}
	}
}
