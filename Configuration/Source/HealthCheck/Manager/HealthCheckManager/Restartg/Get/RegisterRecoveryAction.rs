//! # HealthCheck::Manager::HealthCheckManager::Restartg::Get::RegisterRecoveryAction: store `action` in the recovery-action map under `action.Name`

impl ManagerHealthCheckManager {
	/// Store `action` in the recovery-action map under `action.Name`. The
	/// recovery path does not read this map.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the recovery action row validation
	/// fails.
	pub async fn RegisterRecoveryAction(
		&self,

		action: RecoveryAction,
	) -> Result<()> {
		action.Validate().map_err(AirError::Internal)?;

		let _ = self.RecoveryActions.insert(action.Body.Name.clone(), action);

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
