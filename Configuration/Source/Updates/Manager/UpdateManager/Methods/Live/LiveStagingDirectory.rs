//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Live::LiveStagingDirectory: live cache directory with the `staging` child created

impl ManagerUpdateManager {
	/// Live cache directory with the `staging` child created.
	pub(crate) async fn LiveStagingDirectory(&self) -> Result<PathBuf> {
		let Directory = self.LiveCacheDirectory().await?.join("staging");

		tokio::fs::create_dir_all(&Directory).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create staging directory {}: {}",
				Directory.display(),
				e
			))
		})?;

		Ok(Directory)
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
