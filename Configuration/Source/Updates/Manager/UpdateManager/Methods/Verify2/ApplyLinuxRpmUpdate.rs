//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify2::ApplyLinuxRpmUpdate: platform-specific update installation for Linux (RPM)

impl ManagerUpdateManager {
	/// Platform-specific update installation for Linux (RPM)
	#[cfg(all(target_os = "linux", feature = "rpm"))]
	pub(crate) async fn ApplyLinuxRpmUpdate(
		&self,

		file_path: &Path,
	) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing Linux RPM update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] RPM update package is missing: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"RPM update package not found: {:?}",
				file_path
			)));
		}

		let Installer = Hosted::Environment::Typed::ReadLandRPMInstaller()
			.unwrap_or_else(|| "pkexec".to_string());

		let File_Text = file_path.to_string_lossy().into_owned();

		let Specification =
			Hosted::Process::Specification::New(Installer.as_str())
				.With_Arguments([
					"rpm",
					"-Uvh",
					"--replacepkgs",
					File_Text.as_str(),
				]);

		match Hosted::Process::Run::Await(
			&Specification,
			&Hosted::Process::Cancellation::New(),
		)
		.await
		{
			Ok(Outcome) if Outcome.Success => {
				dev_log!(
					"update",
					"[UpdateManager] RPM update installed: {:?}",
					file_path
				);

				Ok(())
			},

			Ok(Outcome) => {
				dev_log!(
					"update",
					"error: [UpdateManager] '{} rpm -Uvh' failed: {}; package \
					 remains staged at {:?}",
					Installer,
					Outcome.Stderr.Text(),
					file_path
				);

				Err(AirError::Internal(format!(
					"'{} rpm -Uvh' failed: {}",
					Installer,
					Outcome.Stderr.Text()
				)))
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] '{}' is unavailable ({}); package \
					 remains staged at {:?}",
					Installer,
					Error,
					file_path
				);

				Err(AirError::Internal(format!(
					"'{}' is unavailable: {}",
					Installer, Error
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
