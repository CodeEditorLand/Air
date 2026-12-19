//! # HealthCheck::HealthCheckManager: the health registry
//!
//! ## Contract
//!
//! - `HealthCheckManager::new(<Config>) -> Self`: registry with an empty status
//!   map, history and recovery-action map, and the given or default
//!   configuration.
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
//! - The per-service probes are stubs: each sleeps 20-60 ms and compares the
//!   elapsed time with a hard-coded threshold, so a registered service reports
//!   `Healthy` unless the sleep is delayed. The configuration's
//!   `ResponseTimeThresholdMs` is used only for recovery decisions.
//! - Recovery is dispatched by hard-coded service-name match (`authentication`,
//!   `updates`, `downloader`, `indexing`, `grpc`, `connections`). The
//!   registered `RecoveryActions`, and the `RecoveryTrigger` and
//!   `RecoveryActionType` values, are never consulted; the restart functions
//!   only log.
//! - `HandleCriticalAlerts` and `HandleResponseTimeRecovery` only log.
//! - `GetHealthStatistics` divides by the history length, so records with no
//!   measured response time still count toward the average denominator.

use std::sync::Arc;

use bbtree::BBTreeMap;
use tokio::sync::RwLock;

use crate::{AirError, Result, Utility, dev_log};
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

	/// Probe the authentication service: sleeps 50 ms and reports `Degraded`
	/// above 1000 ms elapsed, `Healthy` otherwise.
	async fn CheckAuthenticationService(
		&self,
	) -> (HealthStatus, Option<String>) {
		dev_log!(
			"lifecycle",
			"[HealthCheck] Checking authentication service health"
		);

		let start = std::time::Instant::now();

		// Stub probe: the delay stands in for a real check.
		tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

		let elapsed = start.elapsed();

		// Check response time
		if elapsed.as_millis() > 1000 {
			return (
				HealthStatus::Degraded,
				Some(format!(
					"Authentication service response time too slow: {}ms",
					elapsed.as_millis()
				)),
			);
		}

		dev_log!("lifecycle", "[HealthCheck] Authentication service healthy");

		(HealthStatus::Healthy, None)
	}

	/// Probe the updates service: sleeps 30 ms and reports `Degraded` above
	/// 500 ms elapsed, `Healthy` otherwise.
	async fn CheckUpdatesService(&self) -> (HealthStatus, Option<String>) {
		dev_log!("lifecycle", "[HealthCheck] Checking updates service health");

		let start = std::time::Instant::now();

		// Stub probe: the delay stands in for a real check.
		tokio::time::sleep(tokio::time::Duration::from_millis(30)).await;

		let elapsed = start.elapsed();

		// Check response time
		if elapsed.as_millis() > 500 {
			return (
				HealthStatus::Degraded,
				Some(format!(
					"Updates service response time too slow: {}ms",
					elapsed.as_millis()
				)),
			);
		}

		dev_log!("lifecycle", "[HealthCheck] Updates service healthy");

		(HealthStatus::Healthy, None)
	}

	/// Probe the downloader service: sleeps 40 ms and reports `Degraded` above
	/// 1000 ms elapsed, `Healthy` otherwise.
	async fn CheckDownloaderService(&self) -> (HealthStatus, Option<String>) {
		dev_log!(
			"lifecycle",
			"[HealthCheck] Checking downloader service health"
		);

		let start = std::time::Instant::now();

		// Stub probe: the delay stands in for a real check.
		tokio::time::sleep(tokio::time::Duration::from_millis(40)).await;

		let elapsed = start.elapsed();

		// Check response time
		if elapsed.as_millis() > 1000 {
			return (
				HealthStatus::Degraded,
				Some(format!(
					"Downloader service response time too slow: {}ms",
					elapsed.as_millis()
				)),
			);
		}

		dev_log!("lifecycle", "[HealthCheck] Downloader service healthy");

		(HealthStatus::Healthy, None)
	}

	/// Probe the indexing service: sleeps 60 ms and reports `Degraded` above
	/// 500 ms elapsed, `Healthy` otherwise.
	async fn CheckIndexingService(&self) -> (HealthStatus, Option<String>) {
		dev_log!("lifecycle", "[HealthCheck] Checking indexing service health");

		let start = std::time::Instant::now();

		// Stub probe: the delay stands in for a real check.
		tokio::time::sleep(tokio::time::Duration::from_millis(60)).await;

		let elapsed = start.elapsed();

		// Check response time
		if elapsed.as_millis() > 500 {
			return (
				HealthStatus::Degraded,
				Some(format!(
					"Indexing service response time too slow: {}ms",
					elapsed.as_millis()
				)),
			);
		}

		dev_log!("lifecycle", "[HealthCheck] Indexing service healthy");

		(HealthStatus::Healthy, None)
	}

	/// Probe the gRPC service: sleeps 20 ms and reports `Degraded` above
	/// 200 ms elapsed, `Healthy` otherwise.
	async fn CheckgRPCService(&self) -> (HealthStatus, Option<String>) {
		dev_log!("lifecycle", "[HealthCheck] Checking gRPC service health");

		let start = std::time::Instant::now();

		// Stub probe: the delay stands in for a real check.
		tokio::time::sleep(tokio::time::Duration::from_millis(20)).await;

		let elapsed = start.elapsed();

		// Check response time
		if elapsed.as_millis() > 200 {
			return (
				HealthStatus::Degraded,
				Some(format!(
					"gRPC service response time too slow: {}ms",
					elapsed.as_millis()
				)),
			);
		}

		dev_log!("lifecycle", "[HealthCheck] gRPC service healthy");

		(HealthStatus::Healthy, None)
	}

	/// Probe the connections service: sleeps 35 ms and reports `Degraded`
	/// above 300 ms elapsed, `Healthy` otherwise.
	async fn CheckConnectionsService(&self) -> (HealthStatus, Option<String>) {
		dev_log!(
			"lifecycle",
			"[HealthCheck] Checking connections service health"
		);

		let start = std::time::Instant::now();

		// Stub probe: the delay stands in for a real check.
		tokio::time::sleep(tokio::time::Duration::from_millis(35)).await;

		let elapsed = start.elapsed();

		// Check response time
		if elapsed.as_millis() > 300 {
			return (
				HealthStatus::Degraded,
				Some(format!(
					"Connections service response time too slow: {}ms",
					elapsed.as_millis()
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
	/// `connections` and other services. No recovery is performed.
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
	}

	/// Log a critical warning when `status` is `Unhealthy`.
	async fn HandleCriticalAlerts(
		&self,

		ServiceName:&str,

		status:&HealthStatus,
	) {
		if *status == HealthStatus::Unhealthy {
			dev_log!(
				"lifecycle",
				"warn: [HealthCheck] CRITICAL: Service {} is UNHEALTHY - \
				 immediate attention required",
				ServiceName
			);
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
