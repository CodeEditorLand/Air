impl Struct {

	/// Expand and create the live `Downloader.CacheDirectory`.
	pub(crate) async fn LiveCacheDirectory(&self) -> Result<PathBuf> {
		let config = self.AppState.GetConfiguration().await.Downloader.clone();

		let CacheDirectory =
			ConfigurationManager::Struct::ExpandPath(&config.CacheDirectory)?;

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

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};

use sha2::{Digest, Sha256};

use uuid::Uuid;

use md5;

use crate::{
	AirError,
	Configuration::ConfigurationManager,
	Result,
	Updates::{
		Contract::{
			PackageFormat::PackageFormat,
			PlatformConfig::PlatformConfig,
			PlatformMetadata::Struct as PlatformMetadata,
			UpdateChannel::Enum as UpdateChannel,
			UpdateInfo::Struct as UpdateInfo,
			UpdateStatus::Struct as UpdateStatus,
			UpdateTelemetry::Struct as UpdateTelemetry,
		},
		Lifecycle::{
			DownloadSession::DownloadSession,
			InstallationStatus::Enum as InstallationStatus,
			RollbackHistory::Struct as RollbackHistory,
			RollbackState::Struct as RollbackState,
		},
		Manager::UpdateManager::Struct,
	},
	dev_log,
};
