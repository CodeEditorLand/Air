//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify2::ApplyLinuxDebUpdate: platform-specific update installation for Linux (DEB)

impl ManagerUpdateManager {
	/// Platform-specific update installation for Linux (DEB)
	#[cfg(all(target_os = "linux", feature = "deb"))]
	pub(crate) async fn ApplyLinuxDebUpdate(
		&self,

		file_path: &Path,
	) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing Linux DEB update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] DEB update package is missing: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"DEB update package not found: {:?}",
				file_path
			)));
		}

		let Installer = Hosted::Environment::Typed::ReadLandDEBInstaller()
			.unwrap_or_else(|| "pkexec".to_string());

		let File_Text = file_path.to_string_lossy().into_owned();

		let Specification =
			Hosted::Process::Specification::New(Installer.as_str())
				.With_Arguments(["dpkg", "-i", File_Text.as_str()]);

		match Hosted::Process::Run::Await(
			&Specification,
			&Hosted::Process::Cancellation::New(),
		)
		.await
		{
			Ok(Outcome) if Outcome.Success => {
				dev_log!(
					"update",
					"[UpdateManager] DEB update installed: {:?}",
					file_path
				);

				Ok(())
			},

			Ok(Outcome) => {
				dev_log!(
					"update",
					"error: [UpdateManager] '{} dpkg -i' failed: {}; package \
					 remains staged at {:?}",
					Installer,
					Outcome.Stderr.Text(),
					file_path
				);

				Err(AirError::Internal(format!(
					"'{} dpkg -i' failed: {}",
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
