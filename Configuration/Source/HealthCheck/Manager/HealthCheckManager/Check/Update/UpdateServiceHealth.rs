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

		ServiceName:&str,

		status:HealthStatus,

		ErrorMessage:&Option<String>,

		ResponseTime:u64,
	) -> Result<()> {
		if self
			.ServiceHealth
			.update(ServiceName, |_, ServiceHealth| {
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
			HealthCheckRecord::RecordHealthCheckRecord as HealthCheckRecord,
			HealthStatistics::RecordHealthStatistics as HealthStatistics,
			RecoveryAction::RecordRecoveryAction as RecoveryAction,
			ServiceHealth::RecordServiceHealthRow as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
