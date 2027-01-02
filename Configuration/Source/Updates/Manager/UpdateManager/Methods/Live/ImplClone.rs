//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Live::ImplClone: `Clone` for `UpdateManager`

impl Clone for ManagerUpdateManager {
	fn clone(&self) -> Self {
		Self {
			AppState: self.AppState.clone(),

			background_task: self.background_task.clone(),

			backup_directory: self.backup_directory.clone(),

			cache_directory: self.cache_directory.clone(),

			download_sessions: self.download_sessions.clone(),

			platform_config: self.platform_config.clone(),

			rollback_history: self.rollback_history.clone(),

			staging_directory: self.staging_directory.clone(),

			update_channel: self.update_channel,

			update_status: self.update_status.clone(),
		}
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use md5;

use crate::{
	AirError,
	Configuration::ConfigurationManager,
	Result,
	Updates::{
		Contract::{
			PackageFormat::PackageFormat,
			PlatformConfiguration::PlatformConfiguration,
			PlatformMetadata::ContractPlatformMetadata as PlatformMetadata,
			UpdateChannel::ContractUpdateChannel as UpdateChannel,
			UpdateInfo::ContractUpdateInfoRow as UpdateInfo,
			UpdateStatus::ContractUpdateStatus as UpdateStatus,
			UpdateTelemetry::ContractUpdateTelemetry as UpdateTelemetry,
		},
		Lifecycle::{
			DownloadSession::DownloadSession,
			InstallationStatus::LifecycleInstallationStatus as InstallationStatus,
			RollbackHistory::LifecycleRollbackHistory as RollbackHistory,
			RollbackState::LifecycleRollbackState as RollbackState,
		},
		Manager::UpdateManager::{
			ManagerUpdateManager as UpdateManager,
			ManagerUpdateManager,
		},
	},
	dev_log,
};
