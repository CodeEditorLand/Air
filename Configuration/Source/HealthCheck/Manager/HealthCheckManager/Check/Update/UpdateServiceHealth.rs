impl Struct {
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
use bbtree::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct as ApplicationState;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::HealthCheck::Record::HealthCheckConfig::Struct as HealthCheckConfig;
use crate::HealthCheck::Contract::HealthCheckLevel::Enum as HealthCheckLevel;
use crate::HealthCheck::Record::HealthCheckRecord::Struct as HealthCheckRecord;
use crate::HealthCheck::Record::HealthStatistics::Struct as HealthStatistics;
use crate::HealthCheck::Contract::HealthStatus::Enum as HealthStatus;
use crate::HealthCheck::Record::RecoveryAction::Struct as RecoveryAction;
use crate::HealthCheck::Record::ServiceHealth::Struct as ServiceHealth;
use crate::HealthCheck::Manager::HealthCheckManager::Struct;
