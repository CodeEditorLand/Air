//! # HealthCheck::Manager::HealthCheckManager::New::Check::CheckService: run the probe for `ServiceName` under a 10 s timeout, update the service status, append a history record, trigger recovery when `EnableAutoRecovery` is on and log critical alerts

impl ManagerHealthCheckManager {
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
	pub async fn CheckService(
		&self,

		ServiceName: &str,
	) -> Result<HealthStatus> {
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
}

use std::sync::{Arc, OnceLock};

use tokio::sync::RwLock;

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::ApplicationStateApplicationState as ApplicationState,
		ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
	},
	HealthCheck::{
		Contract::{
			HealthCheckLevel::ContractHealthCheckLevel as HealthCheckLevel,
			HealthStatus::ContractHealthStatus as HealthStatus,
		},
		Manager::HealthCheckManager::ManagerHealthCheckManager,
		Record::{
			HealthCheckConfig::HealthCheckConfiguration as HealthCheckConfig,
			HealthCheckRecord::HealthCheckRecordRow as HealthCheckRecord,
			HealthStatistics::HealthStatisticsRow as HealthStatistics,
			RecoveryAction::RecoveryActionRow as RecoveryAction,
			ServiceHealth::ServiceHealthRow as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
