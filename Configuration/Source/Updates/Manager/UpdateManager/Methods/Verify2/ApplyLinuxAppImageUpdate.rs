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
	/// Platform-specific update installation for Linux (AppImage)
	#[cfg(all(target_os = "linux", feature = "appimage"))]
	async fn ApplyLinuxAppImageUpdate(&self, file_path:&Path) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing Linux AppImage update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] AppImage update package is missing: \
				 {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"AppImage update package not found: {:?}",
				file_path
			)));
		}

		let Current = match std::env::var("LAND_APPIMAGE_PATH") {
			Ok(Path) => PathBuf::from(Path),

			Err(_) => {
				dev_log!(
					"update",
					"error: [UpdateManager] LAND_APPIMAGE_PATH is not set; \
					 cannot replace the running AppImage, package remains \
					 staged at {:?}",
					file_path
				);

				return Err(AirError::Configuration(
					"LAND_APPIMAGE_PATH is not set; cannot replace the running \
					 AppImage"
						.to_string(),
				));
			},
		};

		use std::os::unix::fs::PermissionsExt;

		match std::fs::set_permissions(
			file_path,
			std::fs::Permissions::from_mode(0o755),
		) {
			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] cannot make {:?} executable ({}); \
					 manual installation required",
					file_path,
					Error
				);

				return Err(AirError::Internal(format!(
					"cannot make {:?} executable: {}",
					file_path, Error
				)));
			},

			Ok(_) => {},
		}

		match tokio::fs::rename(file_path, &Current).await {
			Ok(()) => {
				dev_log!(
					"update",
					"[UpdateManager] AppImage replaced at {:?}",
					Current
				);

				Ok(())
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] cannot replace {:?} with {:?} \
					 ({}); manual installation required",
					Current,
					file_path,
					Error
				);

				Err(AirError::Internal(format!(
					"cannot replace {:?} with {:?}: {}",
					Current, file_path, Error
				)))
			},
		}
	}
}
