//! # HealthCheck::Manager::HealthCheckManager::New::Check::CheckUpdatesService: probe the updates service through its recorded application state

impl ManagerHealthCheckManager {
	/// Probe the updates service through its recorded application state.
	pub(super) async fn CheckUpdatesService(
		&self,
	) -> (HealthStatus, Option<String>) {
		dev_log!("lifecycle", "[HealthCheck] Checking updates service health");

		self.ProbeServiceStatus("updates", "Updates").await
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
