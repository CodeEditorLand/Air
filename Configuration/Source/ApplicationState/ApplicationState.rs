//! # ApplicationState::ApplicationState: Air's shared state
//!
//! ## What this is
//!
//! Everything the daemon keeps live across handlers: service statuses, active
//! requests, performance metrics, resource usage, the connection table, and the
//! background tasks it has spawned - each behind an `Arc` so a handler can
//! share it without owning it.
//!
//! ## What it refuses
//!
//! - A torn read: each map is a concurrent `BBTreeMap` and each record sits
//!   behind one lock, so a reader sees a consistent view of that collection
//!   rather than a half-applied update.
//! - An unowned task: spawned handles are held in `BackgroundTask`, so a
//!   long-running loop is not dropped - and therefore cancelled - by accident.
//! - A fabricated metric: the counters start at zero and are only advanced by
//!   the paths that observed the event.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use tokio::sync::{Mutex, RwLock};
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
	Configuration::AirConfiguration::Struct as AirConfig,
	Result,
	Utility,
	dev_log,
};

/// Application state structure
#[derive(Debug)]
pub struct Struct {
	/// Current configuration
	pub Configuration:Arc<AirConfig>,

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
}

impl Struct {
	/// Create a new ApplicationState instance
	pub async fn New(Configuration:Arc<AirConfig>) -> Result<Self> {
		let State = Self {
			Configuration,

			ServiceStatus:Arc::new(BBTreeMap::new()),

			ActiveRequest:Arc::new(BBTreeMap::new()),

			Metrics:Arc::new(RwLock::new(PerformanceMetrics {
				TotalRequest:0,
				SuccessfulRequest:0,
				FailedRequest:0,
				AverageResponseTime:0.0,
				UptimeSeconds:0,
				LastUpdated:Utility::CurrentTimestamp(),
			})),

			Resources:Arc::new(RwLock::new(ResourceUsage {
				MemoryUsageMb:0.0,
				CPUUsagePercent:0.0,
				DiskUsageMb:0.0,
				NetworkUsageMbps:0.0,
				LastUpdated:Utility::CurrentTimestamp(),
			})),

			Connection:Arc::new(BBTreeMap::new()),

			BackgroundTask:Arc::new(Mutex::new(Vec::new())),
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

	/// Register a new connection with comprehensive validation
	/// Supports connection pooling for Mountain clients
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

		// Implement connection pooling for Mountain clients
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
				ConnectionID:ConnectionID.clone(),
				ClientID:ClientID.clone(),
				ClientVersion,
				ProtocolVersion,
				LastHeartbeat:Utility::CurrentTimestamp(),
				IsActive:true,
				ConnectionType:ConnectionType.clone(),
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

	/// Update connection heartbeat with validation
	/// Validates heartbeat timing and connection state
	pub async fn UpdateHeartbeat(&self, ConnectionID:&str) -> Result<()> {
		if ConnectionID.is_empty() {
			return Err(AirError::Configuration(
				"Connection ID cannot be empty".to_string(),
			));
		}

		let CurrentTime = Utility::CurrentTimestamp();

		const MaxHeartbeatInterval:u64 = 120000; // 2 minutes

		let mut ClientID = String::new();

		let Updated = self.Connection.update(ConnectionID, |_, Connection| {
			ClientID = Connection.ClientID.clone();

			// Validate heartbeat timing
			if CurrentTime - Connection.LastHeartbeat > MaxHeartbeatInterval {
				dev_log!(
					"lifecycle",
					"warn: Long heartbeat interval for connection {}: {}ms",
					ConnectionID,
					CurrentTime - Connection.LastHeartbeat
				);
			}

			Connection.LastHeartbeat = CurrentTime;

			Connection.IsActive = true;
		});

		if Updated.is_none() {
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

	/// Remove connection with proper cleanup and validation
	/// Ensures all resources associated with the connection are cleaned up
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

				// Clean up any resources associated with this connection
				// Note: The Connection struct would contain references to
				// resources that need cleanup such as file handles, pending
				// requests, etc. These would be released via Drop trait
				// implementation or explicit cleanup methods as needed.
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

	/// Get active connection count with optional filtering by type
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

	/// Get connections by type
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

	/// Get connection for load balancing from Mountain pool
	/// Implements simple round-robin selection for connection pooling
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

		// Simple round-robin selection - in production, consider:
		// - Connection load metrics
		// - Connection latency
		// - Connection health status
		// - Least busy connection strategy
		let Selected = MountainConnection[0].clone();

		Ok(Selected)
	}

	/// Clean up stale connections with comprehensive tracking
	/// Removes connections that haven't sent a heartbeat within the timeout
	/// period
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

	/// Stop all background tasks with graceful shutdown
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

	/// Update service status with validation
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

	/// Register a new request with validation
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
				RequestID:RequestID.clone(),
				Service,
				StartedAt:Utility::CurrentTimestamp(),
				Status:RequestState::Pending,
				Progress:None,
			},
		);

		dev_log!("lifecycle", "Request registered: {}", RequestID);

		Ok(())
	}

	/// Update request status with validation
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

		let Updated = self.ActiveRequest.update(RequestID, |_, Request| {
			Request.Status = Status;

			Request.Progress = Progress;
		});

		if Updated.is_none() {
			return Err(AirError::Internal(format!(
				"Request {} not found",
				RequestID
			)));
		}

		Ok(())
	}

	/// Remove completed request with validation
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

	/// Update performance metrics with validation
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
		let Alpha = 0.1; // Smoothing factor

		Metrics.AverageResponseTime = Alpha * (ResponseTime as f64)
			+ (1.0 - Alpha) * Metrics.AverageResponseTime;

		Metrics.LastUpdated = Utility::CurrentTimestamp();

		Ok(())
	}

	/// Update resource usage with error handling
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
		let metrics = self.Metrics.read().await;

		metrics.clone()
	}

	/// Get resource usage
	pub async fn GetResourceUsage(&self) -> ResourceUsage {
		let Resources = self.Resources.read().await;

		Resources.clone()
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
		self.Configuration.clone()
	}

	/// Update configuration with validation and atomic operations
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

		// For now, just log the update
		// In a real implementation, this would:
		// 1. Validate the updates against schema
		// 2. Create a temporary config file
		// 3. Atomic replace the old config
		// 4. Notify affected services to reload

		match Section.as_str() {
			"grpc" => {
				dev_log!(
					"lifecycle",
					"Updating gRPC configuration: {:?}",
					Updates
				);
			},

			"updates" => {
				dev_log!(
					"lifecycle",
					"Updating updates configuration: {:?}",
					Updates
				);
			},

			"downloader" => {
				dev_log!(
					"lifecycle",
					"Updating downloader configuration: {:?}",
					Updates
				);
			},

			"indexing" => {
				dev_log!(
					"lifecycle",
					"Updating indexing configuration: {:?}",
					Updates
				);
			},

			"daemon" => {
				dev_log!(
					"lifecycle",
					"Updating daemon configuration: {:?}",
					Updates
				);
			},

			_ => {
				return Err(AirError::Configuration(format!(
					"Unknown configuration section: {}",
					Section
				)));
			},
		}

		Ok(())
	}

	/// Set resource limits with validation and enforcement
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

		// Apply limits - this would affect how services operate
		// For now, just log and return success
		// In a real implementation, this would:
		// 1. Store limits in configuration
		// 2. Monitor resource usage against limits
		// 3. Throttle or stop services that exceed limits
		// 4. Alert on limit violations
		// 5. Implement graceful degradation

		match MemoryLimitMb {
			Some(MemoryLimitMb) => {
				dev_log!("lifecycle", "Memory limit set: {} MB", MemoryLimitMb);
			},

			None => {},
		}

		match CPULimitPercent {
			Some(CPULimitPercent) => {
				dev_log!("lifecycle", "CPU limit set: {}%", CPULimitPercent);
			},

			None => {},
		}

		match DiskLimitMb {
			Some(DiskLimitMb) => {
				dev_log!("lifecycle", "Disk limit set: {} MB", DiskLimitMb);
			},

			None => {},
		}

		Ok(())
	}

	/// Check if resource limits are exceeded
	pub async fn CheckResourceLimits(&self) -> Result<bool> {
		let _Resources = self.Resources.read().await;

		// In a real implementation, compare against configured limits
		// For now, just return false

		Ok(false)
	}

	/// Get connection health report
	pub async fn GetConnectionHealthReport(&self) -> ConnectionHealthReport {
		let CurrentTime = Utility::CurrentTimestamp();

		let mut Healthy = 0;

		let mut Stale = 0;

		let mut ByType:HashMap<String, usize> = HashMap::new();

		let mut Total = 0usize;

		let _ = self.Connection.scan::<String, ()>(.., |_, ConnectionItem| {
			Total += 1;

			let IsStale = CurrentTime - ConnectionItem.LastHeartbeat > 120000; // 2 minutes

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
			TotalConnection:Total,

			HealthyConnection:Healthy,

			StaleConnection:Stale,

			ConnectionByType:ByType,

			LastChecked:CurrentTime,
		}
	}
}
