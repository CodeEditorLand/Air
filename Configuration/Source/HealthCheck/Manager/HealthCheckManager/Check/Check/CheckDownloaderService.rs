//! # HealthCheck::Manager::HealthCheckManager::Check::Check::CheckDownloaderService: probe the downloader service through its recorded application state

impl ManagerHealthCheckManager {
	/// Probe the downloader service through its recorded application state.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn CheckDownloaderService(
		&self,
	) -> (HealthStatus, Option<String>) {
		dev_log!(
			"lifecycle",
			"[HealthCheck] Checking downloader service health"
		);

		self.ProbeServiceStatus("downloader", "Downloader").await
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
