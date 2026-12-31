impl ManagerHealthCheckManager {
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
