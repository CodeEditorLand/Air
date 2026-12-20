//! # HealthCheck::HealthCheckManager: the health registry
//!
//! ## Contract
//!
//! - `HealthCheckManager::new(<Config>) -> Self`: registry with an empty status
//!   map, history and recovery-action map, and the given or default
//!   configuration.
//! - `AttachApplicationState(&self, <State>)`: attaches the application state
//!   read by the probes; later calls are ignored.
//! - `RegisterService(&self, <Name>, <Level>) -> Result<()>`: inserts the
//!   service as `Unknown` with failure count 0.
//! - `CheckService(&self, <Name>) -> Result<HealthStatus>`: runs the named
//!   service's probe under a 10 s timeout, updates the status, appends a
//!   history record, triggers recovery when enabled and returns the status.
//! - `GetOverallHealth(&self) -> HealthStatus`: `Unhealthy` if any service is,
//!   else `Degraded` if any is, else `Healthy` if any is, else `Unknown`.
//! - `GetHealthHistory(&self, <Service>, <Limit>) -> Vec<HealthCheckRecord>`:
//!   newest-first records, optionally filtered and limited.
//! - `GetHealthStatistics(&self) -> HealthStatistics`: status counts plus the
//!   average response time and healthy-record percentage over history.
//! - `MUST` record every check that updates a service in `HealthHistory`
//!   (mechanism: `RecordHealthCheck` after `UpdateServiceHealth`).
//! - `MUST NOT` grow history past `HistoryRetention`: one oldest record is
//!   removed per append (mechanism: the trim in `RecordHealthCheck`).
//! - Refuses a check for an unregistered service: `UpdateServiceHealth` returns
//!   `Internal` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Probes require `AttachApplicationState`; without it a check reports
//!   `Unhealthy`. The authentication, updates, downloader and indexing probes
//!   read the service's recorded `ServiceStatus`, the gRPC probe connects to
//!   `gRPC.BindAddress`, and the connections probe reads
//!   `GetConnectionHealthReport`. The configuration's `ResponseTimeThresholdMs`
//!   is used only for recovery decisions.
//! - Recovery is dispatched by hard-coded service-name match (`authentication`,
//!   `updates`, `downloader`, `indexing`, `grpc`, `connections`); the restart
//!   functions log their actions. `RecoveryTrigger` and `RecoveryActionType`
//!   values are not consulted.
//! - `HandleCriticalAlerts` fires every registered recovery action for an
//!   `Unhealthy` service while `RetryCount < MaxRetries` (increments
//!   `RetryCount`, then runs `PerformRecoveryAction`);
//!   `HandleResponseTimeRecovery` fires actions whose `Trigger` is
//!   `ResponseTimeExceeds(limit)` with `ResponseTime > limit` the same way.
//!   `RecoveryActionType` values are not consulted.
//! - `GetHealthStatistics` divides by the history length, so records with no
//!   measured response time still count toward the average denominator.

use std::sync::{Arc, OnceLock};

use bbtree::BBTreeMap;

use tokio::sync::RwLock;

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::Struct as ApplicationState,
		ServiceStatus::Enum as ServiceStatus,
	},
	Result,
	Utility,
	dev_log,
};

use super::{
	HealthCheckConfig::HealthCheckConfig,
	HealthCheckLevel::Enum as HealthCheckLevel,
	HealthCheckRecord::Struct as HealthCheckRecord,
	HealthStatistics::HealthStatistics,
	HealthStatus::Enum as HealthStatus,
	RecoveryAction::Struct as RecoveryAction,
	ServiceHealth::Struct as ServiceHealth,
};

/// Health check manager: status map, history, recovery rules and thresholds.
#[derive(Debug)]
pub struct HealthCheckManager {

	/// Service health status
	ServiceHealth:Arc<BBTreeMap<String, ServiceHealth>>,

	/// Health check history
	HealthHistory:Arc<RwLock<Vec<HealthCheckRecord>>>,

	/// Recovery actions, keyed by action name; stored but not consulted
	RecoveryActions:Arc<BBTreeMap<String, RecoveryAction>>,

	/// Health check configuration
	config:HealthCheckConfig,

	/// Application state read by the probes; set by `AttachApplicationState`.
	State:OnceLock<Arc<ApplicationState>>,
}

impl HealthCheckManager {

	/// Create a manager with empty maps and history and `config` (or
	/// `HealthCheckConfig::default()` when `None`).
	pub fn new(config:Option<HealthCheckConfig>) -> Self {
		Self {
			HealthHistory:Arc::new(RwLock::new(Vec::new())),

			RecoveryActions:Arc::new(BBTreeMap::new()),

			ServiceHealth:Arc::new(BBTreeMap::new()),

			config:A!(config |> Default),

			State:OnceLock::new(),
		}
	}

	/// Attach the application state read by the probes; later calls are
	/// ignored.
	pub fn AttachApplicationState(&self, state:Arc<ApplicationState>) {
		let _ = self.State.set(state);
	}

	/// Map a service's recorded lifecycle status in `ApplicationState` to a
	/// health verdict.
	async fn ProbeServiceStatus(
		&self,

		ServiceName:&str,

		Label:&str,
	) -> (HealthStatus, Option<String>) {
		let Some(State) = self.State.get() else {
			return (
				HealthStatus::Unhealthy,

				Some(format!("{} service state unavailable", Label)),
			);
		};

		match State.GetServiceStatus(ServiceName).await {
			Some(ServiceStatus::Running) => (HealthStatus::Healthy, None),

			Some(ServiceStatus::Starting) => {
				(
					HealthStatus::Degraded,

					Some(format!("{} service is starting", Label)),
				)
			},

			Some(ServiceStatus::Stopping) => {
				(
					HealthStatus::Unhealthy,

					Some(format!("{} service is stopping", Label)),
				)
			},

			Some(ServiceStatus::Stopped) => {
				(
					HealthStatus::Unhealthy,

					Some(format!("{} service is stopped", Label)),
				)
			},

			Some(ServiceStatus::Error(e)) => {
				(
					HealthStatus::Unhealthy,

					Some(format!("{} service error: {}", Label, e)),
				)
			},

			None => {
				(
					HealthStatus::Unhealthy,

					Some(format!("{} service status unavailable", Label)),
				)
			},
		}
	}

	/// Insert `ServiceName` as `Unknown` at `CheckLevel` with failure count 0
	/// and no recorded time.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn RegisterService(
		&self,

		ServiceName:String,

		CheckLevel:HealthCheckLevel,
	) -> Result<()> {
		let _ = self.ServiceHealth.insert(
			ServiceName.clone(),

			ServiceHealth {
				CheckLevel:CheckLevel.clone(),
				ErrorMessage:None,
				FailureCount:0,
				LastCheck:0,
				LastSuccess:None,
				ResponseTimeMs:None,
				ServiceName:ServiceName.clone(),
				Status:HealthStatus::Unknown,
			},
		);

		dev_log!(
			"lifecycle",

			"[HealthCheck] Registered service for monitoring: {} ({:?})",

			ServiceName,

			CheckLevel
		);

		Ok(())
	}

	/// Run the probe for `ServiceName` under a 10 s timeout, update the
	/// service status, append a history record, trigger recovery when
	/// `EnableAutoRecovery` is on and log critical alerts.
	///
	/// An unknown service name yields `Unhealthy` with an `Unknown service`
	/// message and then fails in `UpdateServiceHealth` because it is not
	/// registered.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `ServiceName` is not registered.
	pub async fn CheckService(&self, ServiceName:&str) -> Result<HealthStatus> {
		let StartTime = Utility::CurrentTimestamp();

		// Probe with a 10 s timeout
		let CheckTimeout = tokio::time::Duration::from_secs(10);

		let (status, ErrorMessage) =
			tokio::time::timeout(CheckTimeout, async {
				match ServiceName {
					"authentication" => self.CheckAuthenticationService().await,
					"updates" => self.CheckUpdatesService().await,
					"downloader" => self.CheckDownloaderService().await,
					"indexing" => self.CheckIndexingService().await,
					"grpc" => self.CheckgRPCService().await,
					"connections" => self.CheckConnectionsService().await,
					_ => {
						dev_log!(
							"lifecycle",

							"warn: [HealthCheck] Unknown service: {}",

							ServiceName
						);

						return (
							HealthStatus::Unhealthy,

							Some(format!("Unknown service: {}", ServiceName)),
						);
					},
				}
			})
			.await
			.map_err(|_| {
				dev_log!(
					"lifecycle",

					"warn: [HealthCheck] Timeout checking service: {}",

					ServiceName
				);

				(
					HealthStatus::Unhealthy,

					Some(format!(
						"Health check timeout for service: {}",

						ServiceName
					)),
				)
			})?;

		let ResponseTime = Utility::CurrentTimestamp() - StartTime;

		// Update service health
		self.UpdateServiceHealth(
			ServiceName,

			status.clone(),

			&ErrorMessage,

			ResponseTime,
		)
		.await?;

		// Record health check
		self.RecordHealthCheck(
			ServiceName,

			status.clone(),

			ResponseTime,

			&ErrorMessage,
		)
		.await;

		// Trigger recovery if needed
		if self.config.EnableAutoRecovery {
			self.TriggerRecoveryIfNeeded(ServiceName).await;
		}

		// Check if alerting is needed
		self.HandleCriticalAlerts(ServiceName, &status).await;

		Ok(status)
	}

	/// Probe the authentication service through its recorded application
	/// state.
	async fn CheckAuthenticationService(
		&self,
	) -> (HealthStatus, Option<String>) {
		dev_log!(
			"lifecycle",

			"[HealthCheck] Checking authentication service health"
		);

		self.ProbeServiceStatus("authentication", "Authentication").await
	}

	/// Probe the updates service through its recorded application state.
	async fn CheckUpdatesService(&self) -> (HealthStatus, Option<String>) {
		dev_log!("lifecycle", "[HealthCheck] Checking updates service health");

		self.ProbeServiceStatus("updates", "Updates").await
	}

	/// Probe the downloader service through its recorded application state.
	async fn CheckDownloaderService(&self) -> (HealthStatus, Option<String>) {
		dev_log!(
			"lifecycle",

			"[HealthCheck] Checking downloader service health"
		);

		self.ProbeServiceStatus("downloader", "Downloader").await
	}

	/// Probe the indexing service through its recorded application state.
	async fn CheckIndexingService(&self) -> (HealthStatus, Option<String>) {
		dev_log!("lifecycle", "[HealthCheck] Checking indexing service health");

		self.ProbeServiceStatus("indexing", "Indexing").await
	}

	/// Probe the gRPC service by connecting to its configured bind address.
	async fn CheckgRPCService(&self) -> (HealthStatus, Option<String>) {
		dev_log!("lifecycle", "[HealthCheck] Checking gRPC service health");

		let Some(State) = self.State.get() else {
			return (
				HealthStatus::Unhealthy,

				Some("gRPC service state unavailable".to_string()),
			);
		};

		if let Some(ServiceStatus::Error(e)) =
			State.GetServiceStatus("grpc").await
		{
			return (
				HealthStatus::Unhealthy,

				Some(format!("gRPC service error: {}", e)),
			);
		}

		let BindAddress = State.Configuration.gRPC.BindAddress.clone();

		match tokio::time::timeout(
			std::time::Duration::from_secs(2),

			tokio::net::TcpStream::connect(&BindAddress),
		)
		.await
		{
			Ok(Ok(_)) => {
				dev_log!("lifecycle", "[HealthCheck] gRPC service healthy");

				(HealthStatus::Healthy, None)
			},

			Ok(Err(e)) => {
				(
					HealthStatus::Unhealthy,

					Some(format!(
						"gRPC bind address {} is unreachable: {}",

						BindAddress, e
					)),
				)
			},

			Err(_) => {
				(
					HealthStatus::Unhealthy,

					Some(format!(
						"gRPC bind address {} timed out",

						BindAddress
					)),
				)
			},
		}
	}

	/// Probe the connections service from the application's connection health
	/// report.
	async fn CheckConnectionsService(&self) -> (HealthStatus, Option<String>) {
		dev_log!(
			"lifecycle",

			"[HealthCheck] Checking connections service health"
		);

		let Some(State) = self.State.get() else {
			return (
				HealthStatus::Unhealthy,

				Some("Connections service state unavailable".to_string()),
			);
		};

		if let Some(ServiceStatus::Error(e)) =
			State.GetServiceStatus("connections").await
		{
			return (
				HealthStatus::Unhealthy,

				Some(format!("Connections service error: {}", e)),
			);
		}

		let Report = State.GetConnectionHealthReport().await;

		if Report.StaleConnection > 0 {
			return (
				HealthStatus::Degraded,

				Some(format!(
					"{} stale connection(s) detected",

					Report.StaleConnection
				)),
			);
		}

		if Report.TotalConnection > 0 && Report.HealthyConnection == 0 {
			return (
				HealthStatus::Degraded,

				Some(format!(
					"no healthy connections among {}",

					Report.TotalConnection
				)),
			);
		}

		dev_log!("lifecycle", "[HealthCheck] Connections service healthy");

		(HealthStatus::Healthy, None)
	}

	/// Write `status`, the check time and `ResponseTime` into the service
	/// entry. `Healthy` resets `FailureCount` and `ErrorMessage` and stamps
	/// `LastSuccess`; `Degraded` and `Unhealthy` increment `FailureCount` and
	/// store the error; `Unknown` keeps the previous counters.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `ServiceName` is not registered.
	async fn UpdateServiceHealth(
		&self,

		ServiceName:&str,

		status:HealthStatus,

		ErrorMessage:&Option<String>,

		ResponseTime:u64,
	) -> Result<()> {
		let Updated =
			self.ServiceHealth.update(ServiceName, |_, ServiceHealth| {
				ServiceHealth.Status = status.clone();

				ServiceHealth.LastCheck = Utility::CurrentTimestamp();

				ServiceHealth.ResponseTimeMs = Some(ResponseTime);

				match status {
					HealthStatus::Healthy => {
						ServiceHealth.LastSuccess =
							Some(Utility::CurrentTimestamp());

						ServiceHealth.FailureCount = 0;

						ServiceHealth.ErrorMessage = None;
					},

					HealthStatus::Degraded | HealthStatus::Unhealthy => {
						ServiceHealth.FailureCount += 1;

						ServiceHealth.ErrorMessage = ErrorMessage.clone();
					},

					HealthStatus::Unknown => {

						// Keep existing state
					},
				}
			});

		if Updated.is_none() {
			return Err(AirError::Internal(format!(
				"Service not registered: {}",

				ServiceName
			)));
		}

		dev_log!(
			"lifecycle",

			"[HealthCheck] Updated health for {}: {:?} ({}ms)",

			ServiceName,

			status,

			ResponseTime
		);

		Ok(())
	}

	/// Append a record with the current timestamp and drop the oldest entry
	/// when the list exceeds `HistoryRetention`.
	async fn RecordHealthCheck(
		&self,

		ServiceName:&str,

		status:HealthStatus,

		ResponseTime:u64,

		ErrorMessage:&Option<String>,
	) {
		let mut history = self.HealthHistory.write().await;

		let record = HealthCheckRecord {
			ErrorMessage:ErrorMessage.clone(),

			ResponseTimeMs:Some(ResponseTime),

			ServiceName:ServiceName.to_string(),

			Status:status,

			Timestamp:Utility::CurrentTimestamp(),
		};

		history.push(record);

		// Trim history to retention limit
		if history.len() > self.config.HistoryRetention {
			history.remove(0);
		}
	}

	/// Read the service's failure count and last response time; start
	/// `PerformRecoveryAction` when the count reaches
	/// `ConsecutiveFailuresThreshold`, and `HandleResponseTimeRecovery` when
	/// the response time exceeds `ResponseTimeThresholdMs`.
	async fn TriggerRecoveryIfNeeded(&self, ServiceName:&str) {
		let Snapshot =
			self.ServiceHealth.read(ServiceName, |_, ServiceHealth| {
				(ServiceHealth.FailureCount, ServiceHealth.ResponseTimeMs)
			});

		let Some((FailureCount, ResponseTimeMs)) = Snapshot else {
			return;
		};

		// Check if recovery is needed based on failure count
		if FailureCount >= self.config.ConsecutiveFailuresThreshold {
			dev_log!(
				"lifecycle",

				"warn: [HealthCheck] Service {} has {} consecutive failures, \
				 triggering recovery",
				ServiceName,

				FailureCount
			);

			self.PerformRecoveryAction(ServiceName).await;
		}

		// Check if recovery is needed based on response time
		match ResponseTimeMs {
			Some(ResponseTime) => {
				if ResponseTime > self.config.ResponseTimeThresholdMs {
					dev_log!(
						"lifecycle",

						"warn: [HealthCheck] Service {} response time {}ms \
						 exceeds threshold {}ms",
						ServiceName,

						ResponseTime,

						self.config.ResponseTimeThresholdMs
					);

					self.HandleResponseTimeRecovery(ServiceName, ResponseTime)
						.await;
				}
			},

			None => {},
		}
	}

	/// Log a response-time warning, with different text for `grpc`,
	/// `connections` and other services, then fire every registered
	/// `RecoveryAction` whose trigger is `ResponseTimeExceeds(limit)` with
	/// `ResponseTime > limit` and `RetryCount < MaxRetries`.
	async fn HandleResponseTimeRecovery(
		&self,

		ServiceName:&str,

		ResponseTime:u64,
	) {
		dev_log!(
			"lifecycle",

			"[HealthCheck] Handling response time recovery for {}: {}ms",

			ServiceName,

			ResponseTime
		);

		match ServiceName {
			"grpc" => {
				dev_log!(
					"lifecycle",

					"warn: [HealthCheck] Response time recovery: Optimizing \
					 gRPC server for {}",
					ServiceName
				);
			},

			"connections" => {
				dev_log!(
					"lifecycle",

					"warn: [HealthCheck] Response time recovery: Optimizing \
					 connections for {}",
					ServiceName
				);
			},

			_ => {
				dev_log!(
					"lifecycle",

					"warn: [HealthCheck] Response time recovery: Generic \
					 optimization for {}",
					ServiceName
				);
			},
		}

		let mut Triggered:Vec<String> = Vec::new();

		let _ = self.RecoveryActions.scan::<String, ()>(.., |Name, Action| {
			let Matches = Action.ServiceName == ServiceName
				&& Action.RetryCount < Action.MaxRetries
				&& matches!(
					Action.Trigger,

					crate::HealthCheck::RecoveryTrigger::Enum::ResponseTimeExceeds(
						Limit
					) if ResponseTime > Limit
				);

			if Matches {
				Triggered.push(Name.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for Name in Triggered {
			let _ = self.RecoveryActions.update(&Name, |_, Action| {
				Action.RetryCount = Action.RetryCount.saturating_add(1);
			});

			dev_log!(
				"lifecycle",

				"[HealthCheck] Firing response-time recovery action '{}' for {}",

				Name,

				ServiceName
			);

			self.PerformRecoveryAction(ServiceName).await;
		}
	}

	/// Log a critical warning when `status` is `Unhealthy`.
	async fn HandleCriticalAlerts(
		&self,

		ServiceName:&str,

		status:&HealthStatus,
	) {
		if *status != HealthStatus::Unhealthy {
			return;
		}

		dev_log!(
			"lifecycle",

			"warn: [HealthCheck] CRITICAL: Service {} is UNHEALTHY - \
			 immediate attention required",
			ServiceName
		);

		// Fire every registered recovery action for this service that still
		// has retries left.
		let mut Triggered:Vec<String> = Vec::new();

		let _ = self.RecoveryActions.scan::<String, ()>(.., |Name, Action| {
			if Action.ServiceName == ServiceName
				&& Action.RetryCount < Action.MaxRetries
			{
				Triggered.push(Name.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for Name in Triggered {
			let _ = self.RecoveryActions.update(&Name, |_, Action| {
				Action.RetryCount = Action.RetryCount.saturating_add(1);
			});

			dev_log!(
				"lifecycle",

				"[HealthCheck] Firing recovery action '{}' for {}",

				Name,

				ServiceName
			);

			self.PerformRecoveryAction(ServiceName).await;
		}
	}

	/// Run the hard-coded recovery function for `ServiceName` under
	/// `RecoveryTimeoutSec`, logging success, failure or timeout.
	///
	/// An unknown service name logs a warning and succeeds.
	async fn PerformRecoveryAction(&self, ServiceName:&str) {
		dev_log!(
			"lifecycle",

			"[HealthCheck] Performing recovery action for {}",

			ServiceName
		);

		let RecoveryTimeout =
			tokio::time::Duration::from_secs(self.config.RecoveryTimeoutSec);

		let result = tokio::time::timeout(RecoveryTimeout, async {
			match ServiceName {
				"authentication" => self.RestartAuthenticationService().await,
				"updates" => self.RestartUpdatesService().await,
				"downloader" => self.RestartDownloaderService().await,
				"indexing" => self.RestartIndexingService().await,
				"grpc" => self.RestartgRPCService().await,
				"connections" => self.ResetConnectionsService().await,
				_ => {
					dev_log!(
						"lifecycle",

						"warn: [HealthCheck] No specific recovery action for \
						 {}",
						ServiceName
					);

					Ok(())
				},
			}
		})
		.await;

		match result {
			Ok(Ok(())) => {
				dev_log!(
					"lifecycle",

					"[HealthCheck] Recovery action completed successfully for \
					 {}",
					ServiceName
				);
			},

			Ok(Err(e)) => {
				dev_log!(
					"lifecycle",

					"warn: [HealthCheck] Recovery action failed for {}: {:?}",

					ServiceName,

					e
				);
			},

			Err(_) => {
				dev_log!(
					"lifecycle",

					"warn: [HealthCheck] Recovery action timed out for {}",

					ServiceName
				);
			},
		}
	}

	/// Log that the authentication service would be restarted and succeed.
	///
	/// # Errors
	///
	/// Never returns `Err` today.
	async fn RestartAuthenticationService(&self) -> Result<()> {
		dev_log!(
			"lifecycle",

			"warn: [HealthCheck] Recovery: Restarting authentication service"
		);

		Ok(())
	}

	/// Log that the updates service would be restarted and succeed.
	///
	/// # Errors
	///
	/// Never returns `Err` today.
	async fn RestartUpdatesService(&self) -> Result<()> {
		dev_log!(
			"lifecycle",

			"warn: [HealthCheck] Recovery: Restarting updates service"
		);

		Ok(())
	}

	/// Log that the downloader service would be restarted and succeed.
	///
	/// # Errors
	///
	/// Never returns `Err` today.
	async fn RestartDownloaderService(&self) -> Result<()> {
		dev_log!(
			"lifecycle",

			"warn: [HealthCheck] Recovery: Restarting downloader service"
		);

		Ok(())
	}

	/// Log that the indexing service would be restarted and succeed.
	///
	/// # Errors
	///
	/// Never returns `Err` today.
	async fn RestartIndexingService(&self) -> Result<()> {
		dev_log!(
			"lifecycle",

			"warn: [HealthCheck] Recovery: Restarting indexing service"
		);

		Ok(())
	}

	/// Log that the gRPC server would be restarted and succeed.
	///
	/// # Errors
	///
	/// Never returns `Err` today.
	async fn RestartgRPCService(&self) -> Result<()> {
		dev_log!(
			"lifecycle",

			"warn: [HealthCheck] Recovery: Restarting gRPC server"
		);

		Ok(())
	}

	/// Log that the connections service would be reset and succeed.
	///
	/// # Errors
	///
	/// Never returns `Err` today.
	async fn ResetConnectionsService(&self) -> Result<()> {
		dev_log!(
			"lifecycle",

			"warn: [HealthCheck] Recovery: Resetting connections service"
		);

		Ok(())
	}

	/// Return `Unhealthy` when any service is unhealthy, else `Degraded` when
	/// any is degraded, else `Healthy` when any is healthy, else `Unknown`.
	/// `Unknown` services are ignored.
	pub async fn GetOverallHealth(&self) -> HealthStatus {
		let mut HealthyCount = 0;

		let mut DegradedCount = 0;

		let mut UnhealthyCount = 0;

		let _ =
			self.ServiceHealth.scan::<String, ()>(.., |_, ServiceHealth| {
				match ServiceHealth.Status {
					HealthStatus::Healthy => HealthyCount += 1,

					HealthStatus::Degraded => DegradedCount += 1,

					HealthStatus::Unhealthy => UnhealthyCount += 1,

					HealthStatus::Unknown => {},
				}

				std::ops::ControlFlow::Continue(())
			});

		if UnhealthyCount > 0 {
			HealthStatus::Unhealthy
		} else if DegradedCount > 0 {
			HealthStatus::Degraded
		} else if HealthyCount > 0 {
			HealthStatus::Healthy
		} else {
			HealthStatus::Unknown
		}
	}

	/// Clone the stored status for `service_name`, if registered.
	pub async fn GetServiceHealth(
		&self,

		service_name:&str,
	) -> Option<ServiceHealth> {
		self.ServiceHealth.get_cloned(service_name)
	}

	/// Return history records newest first, filtered to `service_name` when
	/// given and truncated to `limit` when given.
	pub async fn GetHealthHistory(
		&self,

		service_name:Option<&str>,

		limit:Option<usize>,
	) -> Vec<HealthCheckRecord> {
		let History = self.HealthHistory.read().await;

		let mut FilteredHistory:Vec<HealthCheckRecord> = match service_name {
			Some(service) => {
				History
					.iter()
					.filter(|Record| Record.ServiceName == service)
					.cloned()
					.collect()
			},

			None => History.clone(),
		};

		// Reverse to get most recent first
		FilteredHistory.reverse();

		// Apply limit
		match limit {
			Some(limit) => {
				FilteredHistory.truncate(limit);
			},

			None => {},
		}

		FilteredHistory
	}

	/// Store `action` in the recovery-action map under `action.Name`. The
	/// recovery path does not read this map.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn RegisterRecoveryAction(
		&self,

		action:RecoveryAction,
	) -> Result<()> {
		let _ = self.RecoveryActions.insert(action.Name.clone(), action);

		Ok(())
	}

	/// Count services by status and compute `AverageResponseTimeMs` and
	/// `SuccessRate` from the history. `TotalChecks` is the history length;
	/// the average divides by that length even for records with
	/// `ResponseTimeMs` `None`, and `SuccessRate` is the percentage of
	/// `Healthy` records.
	pub async fn GetHealthStatistics(&self) -> HealthStatistics {
		let history = self.HealthHistory.read().await;

		// Count service statuses
		let mut HealthyServices = 0;

		let mut DegradedServices = 0;

		let mut UnhealthyServices = 0;

		let mut TotalServices = 0usize;

		let _ =
			self.ServiceHealth.scan::<String, ()>(.., |_, ServiceHealth| {
				TotalServices += 1;

				match ServiceHealth.Status {
					HealthStatus::Healthy => HealthyServices += 1,

					HealthStatus::Degraded => DegradedServices += 1,

					HealthStatus::Unhealthy => UnhealthyServices += 1,

					HealthStatus::Unknown => {},
				}

				std::ops::ControlFlow::Continue(())
			});

		// Get health statistics
		let mut Statistics = HealthStatistics {
			AverageResponseTimeMs:0.0,

			DegradedServices,

			HealthyServices,

			SuccessRate:0.0,

			TotalChecks:history.len(),

			TotalServices,

			UnhealthyServices,
		};

		// Calculate response time and success rate
		if !history.is_empty() {
			let mut TotalResponseTime = 0;

			let mut SuccessfulChecks = 0;

			for Record in history.iter() {
				match Record.ResponseTimeMs {
					Some(ResponseTime) => {
						TotalResponseTime += ResponseTime;
					},

					None => {},
				}

				if Record.Status == HealthStatus::Healthy {
					SuccessfulChecks += 1;
				}
			}

			Statistics.AverageResponseTimeMs =
				TotalResponseTime as f64 / history.len() as f64;

			Statistics.SuccessRate =
				SuccessfulChecks as f64 / history.len() as f64 * 100.0;
		}

		Statistics
	}
}
