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
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::dev_log;
use crate::Updates::Lifecycle::DownloadSession::DownloadSession;
use crate::Updates::Lifecycle::InstallationStatus::Enum as InstallationStatus;
use crate::Updates::Contract::PackageFormat::PackageFormat;
use crate::Updates::Contract::PlatformConfig::PlatformConfig;
use crate::Updates::Contract::PlatformMetadata::Struct as PlatformMetadata;
use crate::Updates::Lifecycle::RollbackHistory::Struct as RollbackHistory;
use crate::Updates::Lifecycle::RollbackState::Struct as RollbackState;
use crate::Updates::Contract::UpdateChannel::Enum as UpdateChannel;
use crate::Updates::Contract::UpdateInfo::Struct as UpdateInfo;
use crate::Updates::Contract::UpdateStatus::Struct as UpdateStatus;
use crate::Updates::Contract::UpdateTelemetry::Struct as UpdateTelemetry;
use crate::Updates::Manager::UpdateManager::Struct;

impl Struct {
	/// Remove cached files older than seven days, skipping directories.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the cache directory or an entry
	/// cannot be read or removed.
	pub async fn CleanupOldUpdates(&self) -> Result<()> {
		dev_log!("update", "[UpdateManager] Cleaning up old update files");

		let CacheDirectory = self.LiveCacheDirectory().await?;

		let mut entries =
			tokio::fs::read_dir(&CacheDirectory).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read cache directory: {}",
					e
				))
			})?;

		let mut cleaned_count = 0;

		let now = std::time::SystemTime::now();

		while let Some(entry) = entries.next_entry().await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read directory entry: {}",
				e
			))
		})? {
			let path = entry.path();

			let metadata = entry.metadata().await.map_err(|e| {
				AirError::FileSystem(format!("Failed to get metadata: {}", e))
			})?;

			// Skip directories and recent files (within 7 days)
			if path.is_dir()
				|| metadata.modified().unwrap_or(now)
					> now
						.checked_sub(Duration::from_secs(7 * 24 * 3600))
						.unwrap_or(now)
			{
				continue;
			}

			dev_log!(
				"update",
				"[UpdateManager] Removing old update file: {:?}",
				path
			);

			tokio::fs::remove_file(&path).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to remove {}: {}",
					path.display(),
					e
				))
			})?;

			cleaned_count += 1;
		}

		dev_log!(
			"update",
			"[UpdateManager] Cleaned up {} old update files",
			cleaned_count
		);

		Ok(())
	}
}
