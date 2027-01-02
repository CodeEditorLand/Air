//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify2::ApplyMacOSUpdate: platform-specific update installation for macOS

impl ManagerUpdateManager {
	/// Platform-specific update installation for macOS
	#[cfg(target_os = "macos")]
	pub(crate) async fn ApplyMacOSUpdate(
		&self,

		file_path: &Path,
	) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Installing macOS update: {:?}",
			file_path
		);

		if !file_path.is_file() {
			dev_log!(
				"update",
				"warn: [UpdateManager] macOS update package is missing: {:?}",
				file_path
			);

			return Err(AirError::FileSystem(format!(
				"macOS update package not found: {:?}",
				file_path
			)));
		}

		let File_Text = file_path.to_string_lossy().into_owned();

		let Attach = Hosted::Process::Specification::New("hdiutil")
			.With_Arguments([
				"attach",
				"-nobrowse",
				"-noautoopen",
				File_Text.as_str(),
			]);

		let MountOutput = match Hosted::Process::Run::Await(
			&Attach,
			&Hosted::Process::Cancellation::New(),
		)
		.await
		{
			Ok(Outcome) if Outcome.Success => Outcome.Stdout.Text(),

			Ok(Outcome) => {
				dev_log!(
					"update",
					"error: [UpdateManager] hdiutil attach failed: {}",
					Outcome.Stderr.Text()
				);

				return Err(AirError::Internal(format!(
					"hdiutil attach failed for {:?}: {}",
					file_path,
					Outcome.Stderr.Text()
				)));
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] hdiutil is unavailable ({}); \
					 update package remains staged at {:?}",
					Error,
					file_path
				);

				return Err(AirError::Internal(format!(
					"hdiutil is unavailable: {}",
					Error
				)));
			},
		};

		let MountPoint = A!(MountOutput
			.lines()
			.filter_map(|Line| Line.split(char::from(9)).last())
			.find(|Entry| Entry.starts_with("/Volumes/"))
			|> Default)
		.trim()
		.to_string();

		if MountPoint.is_empty() {
			dev_log!(
				"update",
				"error: [UpdateManager] hdiutil reported no mount point; \
				 update package remains staged"
			);

			return Err(AirError::Internal(format!(
				"hdiutil reported no mount point for {:?}",
				file_path
			)));
		}

		let Destination =
			Hosted::Environment::Typed::ReadLandMacOSInstallDirectory()
				.unwrap_or_else(|| "/Applications".to_string());

		let Bundle = std::fs::read_dir(&MountPoint)
			.ok()
			.and_then(|Entries| {
				Entries.filter_map(|Entry| Entry.ok()).find(|Entry| {
					Entry.path().extension().and_then(|E| E.to_str())
						== Some("app")
				})
			})
			.map(|Entry| Entry.path());

		let Bundle = A!(Take_Some_Or(Bundle, Path, {
			dev_log!(
				"update",
				"error: [UpdateManager] no .app bundle found at {:?}",
				MountPoint
			);

			let Detach = Hosted::Process::Specification::New("hdiutil")
				.With_Arguments(["detach", MountPoint.as_str()]);

			let _ = Hosted::Process::Run::Await(
				&Detach,
				&Hosted::Process::Cancellation::New(),
			)
			.await;

			return Err(AirError::Internal(format!(
				"no .app bundle found at {:?}",
				MountPoint
			)));
		}));

		let Bundle_Text = Bundle.to_string_lossy().into_owned();

		let Copy = Hosted::Process::Specification::New("cp").With_Arguments([
			"-R",
			Bundle_Text.as_str(),
			Destination.as_str(),
		]);

		match Hosted::Process::Run::Await(
			&Copy,
			&Hosted::Process::Cancellation::New(),
		)
		.await
		{
			Ok(Outcome) if Outcome.Success => {
				dev_log!(
					"update",
					"[UpdateManager] installed {:?} into {}",
					Bundle,
					Destination
				);
			},

			Ok(Outcome) => {
				let Detail = Outcome.Stderr.Text();

				dev_log!(
					"update",
					"error: [UpdateManager] copying {:?} failed: {}",
					Bundle,
					Detail
				);

				let Detach = Hosted::Process::Specification::New("hdiutil")
					.With_Arguments(["detach", MountPoint.as_str()]);

				let _ = Hosted::Process::Run::Await(
					&Detach,
					&Hosted::Process::Cancellation::New(),
				)
				.await;

				return Err(AirError::Internal(format!(
					"copying {:?} into {} failed: {}",
					Bundle, Destination, Detail
				)));
			},

			Err(Error) => {
				dev_log!(
					"update",
					"error: [UpdateManager] cp failed ({}); update package \
					 remains staged at {:?}",
					Error,
					file_path
				);

				let Detach = Hosted::Process::Specification::New("hdiutil")
					.With_Arguments(["detach", MountPoint.as_str()]);

				let _ = Hosted::Process::Run::Await(
					&Detach,
					&Hosted::Process::Cancellation::New(),
				)
				.await;

				return Err(AirError::Internal(format!(
					"cp is unavailable: {}",
					Error
				)));
			},
		}

		let Detach = Hosted::Process::Specification::New("hdiutil")
			.With_Arguments(["detach", MountPoint.as_str()]);

		match Hosted::Process::Run::Await(
			&Detach,
			&Hosted::Process::Cancellation::New(),
		)
		.await
		{
			Err(Error) => {
				dev_log!(
					"update",
					"warn: [UpdateManager] could not detach {:?}: {}",
					MountPoint,
					Error
				);
			},

			Ok(_) => {},
		}

		Ok(())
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
