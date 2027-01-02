//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify2::ApplyWindowsUpdate: platform-specific update installation for Windows

impl ManagerUpdateManager {
	/// Platform-specific update installation for Windows
	#[cfg(target_os = "windows")]
	pub(crate) async fn ApplyWindowsUpdate(
		&self,

		file_path: &Path,
	) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing Windows update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] Windows update package is missing: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"Windows update package not found: {:?}",
				file_path
			)));
		}

		let Updater = Hosted::Environment::Typed::ReadLandWindowsUpdater()
			.unwrap_or_else(|| "updater.exe".to_string());

		// The updater must outlive this process to replace running files, so
		// spawn it and return without waiting for it.
		let File_Text = file_path.to_string_lossy().into_owned();

		let Specification =
			Hosted::Process::Specification::New(Updater.as_str())
				.With_Arguments(["--install", File_Text.as_str()]);

		match Hosted::Process::Spawn::Live(
			&Specification,
			Hosted::Platform::Process::Ownership::Policy::Enum::Detached,
			None,
		) {
			Ok(Child) => {
				dev_log!(
					"update",
					"[UpdateManager] Windows updater started (pid {:?})",
					Child.PID()
				);

				Ok(())
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] cannot start '{}' ({}); update \
					 package remains staged at {:?}",
					Updater,
					Error,
					file_path
				);

				Err(AirError::Internal(format!(
					"Windows updater '{}' could not be started: {}",
					Updater, Error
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
