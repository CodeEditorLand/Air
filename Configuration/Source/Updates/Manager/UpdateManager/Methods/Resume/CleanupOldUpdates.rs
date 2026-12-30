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

		let now = Hosted::Time::Now_Millis::Fn();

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
			let cutoff = now.saturating_sub(7 * 24 * 3600 * 1000);

			if path.is_dir()

				|| metadata
					.modified()
					.ok()
					.map(Hosted::Time::Unix_Millis::Fn)
					.unwrap_or(now)

					> cutoff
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
