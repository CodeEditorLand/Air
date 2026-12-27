impl Struct {
	/// Copy the downloaded package into a version-specific staging directory
	/// and verify its checksum.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the package is missing or a
	/// directory operation fails, and `AirError::Network` on checksum
	/// mismatch.
	pub async fn StageUpdate(&self, update_info:&UpdateInfo) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Staging update for version {}",
			update_info.version
		);

		let mut status = self.update_status.write().await;

		status.installation_status = InstallationStatus::Staging;

		drop(status);

		let file_path = self
			.LiveCacheDirectory()
			.await?
			.join(format!("update-{}.bin", update_info.version));

		A!(Guard(
			file_path.exists(),
			AirError::FileSystem(
				"Update file not found. Download first.".to_string()
			)
		));

		// Create version-specific staging directory
		let stage_dir =
			self.LiveStagingDirectory().await?.join(&update_info.version);

		tokio::fs::create_dir_all(&stage_dir).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create staging directory: {}",
				e
			))
		})?;

		// Copy update package to staging
		let staged_file = stage_dir.join("update.bin");

		tokio::fs::copy(&file_path, &staged_file).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to stage update package: {}",
				e
			))
		})?;

		// Verify staged package
		self.VerifyChecksum(&staged_file, &update_info.checksum).await?;

		dev_log!(
			"update",
			"[UpdateManager] Update staged successfully in: {:?}",
			stage_dir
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
