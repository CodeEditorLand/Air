//! # HealthCheck::Manager::HealthCheckManager::New::New::RegisterService: insert `ServiceName` as `Unknown` at `CheckLevel` with failure count 0 and no recorded time

impl ManagerHealthCheckManager {
	/// Insert `ServiceName` as `Unknown` at `CheckLevel` with failure count 0
	/// and no recorded time.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the service health row validation
	/// fails.
	pub async fn RegisterService(
		&self,

		ServiceName: String,

		CheckLevel: HealthCheckLevel,
	) -> Result<()> {
		let Row = ServiceHealthBody {
			CheckLevel: CheckLevel.clone(),

			ErrorMessage: None,

			FailureCount: 0,

			LastCheck: 0,

			LastSuccess: None,

			ResponseTimeMs: None,

			ServiceName: ServiceName.clone(),

			Status: HealthStatus::Unknown,
		}
		.Into_Row();

		Row.Validate().map_err(AirError::Internal)?;

		let _ = self.ServiceHealth.insert(ServiceName.clone(), Row);

		dev_log!(
			"lifecycle",
			"[HealthCheck] Registered service for monitoring: {} ({:?})",
			ServiceName,
			CheckLevel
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
			ServiceHealth::{
				RecordServiceHealthRow as ServiceHealthBody,
				ServiceHealthRow as ServiceHealth,
			},
		},
	},
	Result,
	Utility,
	dev_log,
};
