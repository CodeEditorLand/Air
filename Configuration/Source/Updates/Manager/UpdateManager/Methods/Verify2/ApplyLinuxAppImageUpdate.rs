//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify2::ApplyLinuxAppImageUpdate: platform-specific update installation for Linux (AppImage)

impl ManagerUpdateManager {
	/// Platform-specific update installation for Linux (AppImage)
	#[cfg(all(target_os = "linux", feature = "appimage"))]
	pub(crate) async fn ApplyLinuxAppImageUpdate(
		&self,

		file_path: &Path,
	) -> Result<()> {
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

		let Current = match Hosted::Environment::Typed::ReadLandAppImagePath() {
			Some(Path) => PathBuf::from(Path),

			None => {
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

		use std::os::unix::fs::PermissionsExt;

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
