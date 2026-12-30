impl Struct {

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

use bbtree::BBTreeMap;

use tokio::sync::RwLock;

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::Struct as ApplicationState,
		ServiceStatus::Enum as ServiceStatus,
	},
	HealthCheck::{
		Contract::{
			HealthCheckLevel::Enum as HealthCheckLevel,
			HealthStatus::Enum as HealthStatus,
		},
		Manager::HealthCheckManager::Struct,
		Record::{
			HealthCheckConfig::Struct as HealthCheckConfig,
			HealthCheckRecord::Struct as HealthCheckRecord,
			HealthStatistics::Struct as HealthStatistics,
			RecoveryAction::Struct as RecoveryAction,
			ServiceHealth::Struct as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
