//! # HealthCheck::Manager::HealthCheckManager::Check::Update::UpdateServiceHealth: write `status`, the check time and `ResponseTime` into the service entry

impl ManagerHealthCheckManager {
	/// Write `status`, the check time and `ResponseTime` into the service
	/// entry. `Healthy` resets `FailureCount` and `ErrorMessage` and stamps
	/// `LastSuccess`; `Degraded` and `Unhealthy` increment `FailureCount` and
	/// store the error; `Unknown` keeps the previous counters.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `ServiceName` is not registered.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn UpdateServiceHealth(
		&self,

		ServiceName: &str,

		status: HealthStatus,

		ErrorMessage: &Option<String>,

		ResponseTime: u64,
	) -> Result<()> {
		if self
			.ServiceHealth
			.update(ServiceName, |_, ServiceHealth| {
				ServiceHealth.Body.Status = status.clone();

				ServiceHealth.Body.LastCheck = Utility::CurrentTimestamp();

				ServiceHealth.Body.ResponseTimeMs = Some(ResponseTime);

				match status {
					HealthStatus::Healthy => {
						ServiceHealth.Body.LastSuccess =
							Some(Utility::CurrentTimestamp());

						ServiceHealth.Body.FailureCount = 0;

						ServiceHealth.Body.ErrorMessage = None;
					},

					HealthStatus::Degraded | HealthStatus::Unhealthy => {
						ServiceHealth.Body.FailureCount += 1;

						ServiceHealth.Body.ErrorMessage = ErrorMessage.clone();
					},

					HealthStatus::Unknown => {

						// Keep existing state
					},
				}

				let Measure = ServiceHealth.Body.Measure();

				ServiceHealth.Measure = Measure;
			})
			.is_none()
		{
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
