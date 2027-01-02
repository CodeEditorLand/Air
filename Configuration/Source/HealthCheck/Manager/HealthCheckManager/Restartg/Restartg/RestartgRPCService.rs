//! # HealthCheck::Manager::HealthCheckManager::Restartg::Restartg::RestartgRPCService: log that the gRPC server would be restarted and succeed

impl ManagerHealthCheckManager {
	/// Log that the gRPC server would be restarted and succeed.
	///
	/// # Errors
	///
	/// Never returns `Err` today.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn RestartgRPCService(
		&self,
	) -> Result<()> {
		dev_log!(
			"lifecycle",
			"warn: [HealthCheck] Recovery: Restarting gRPC server"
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
