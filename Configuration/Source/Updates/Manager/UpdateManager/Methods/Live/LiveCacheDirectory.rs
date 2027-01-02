//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Live::LiveCacheDirectory: expand and create the live `Downloader.CacheDirectory`

impl ManagerUpdateManager {
	/// Expand and create the live `Downloader.CacheDirectory`.
	pub(crate) async fn LiveCacheDirectory(&self) -> Result<PathBuf> {
		let config = self.AppState.GetConfiguration().await.Downloader.clone();

		let CacheDirectory =
			ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(&config.CacheDirectory)?;

		if !CacheDirectory.exists() {
			tokio::fs::create_dir_all(&CacheDirectory).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create cache directory {}: {}",
					CacheDirectory.display(),
					e
				))
			})?;
		}

		Ok(CacheDirectory)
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
		Manager::UpdateManager::ManagerUpdateManager,
	},
	dev_log,
};
