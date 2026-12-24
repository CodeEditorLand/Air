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
			.cache_directory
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
