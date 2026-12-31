impl ManagerHealthCheckManager {
	/// Log that the connections service would be reset and succeed.
	///
	/// # Errors
	///
	/// Never returns `Err` today.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn ResetConnectionsService(
		&self,
	) -> Result<()> {
		dev_log!(
			"lifecycle",
			"warn: [HealthCheck] Recovery: Resetting connections service"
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
