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
	/// Platform-specific update installation for macOS
	#[cfg(target_os = "macos")]
	async fn ApplyMacOSUpdate(&self, file_path:&Path) -> Result<()> {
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

		let MountOutput = match tokio::process::Command::new("hdiutil")
			.arg("attach")
			.arg("-nobrowse")
			.arg("-noautoopen")
			.arg(file_path)
			.output()
			.await
		{
			Ok(Output) if Output.status.success() => {
				String::from_utf8_lossy(&Output.stdout).into_owned()
			},

			Ok(Output) => {
				dev_log!(
					"update",
					"error: [UpdateManager] hdiutil attach failed: {}",
					String::from_utf8_lossy(&Output.stderr)
				);

				return Err(AirError::Internal(format!(
					"hdiutil attach failed for {:?}: {}",
					file_path,
					String::from_utf8_lossy(&Output.stderr)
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

		let Destination = std::env::var("LAND_MACOS_INSTALL_DIR")
			.unwrap_or_else(|_| "/Applications".to_string());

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

			let _ = tokio::process::Command::new("hdiutil")
				.arg("detach")
				.arg(&MountPoint)
				.output()
				.await;

			return Err(AirError::Internal(format!(
				"no .app bundle found at {:?}",
				MountPoint
			)));
		}));

		match tokio::process::Command::new("cp")
			.arg("-R")
			.arg(&Bundle)
			.arg(&Destination)
			.output()
			.await
		{
			Ok(Output) if Output.status.success() => {
				dev_log!(
					"update",
					"[UpdateManager] installed {:?} into {}",
					Bundle,
					Destination
				);
			},

			Ok(Output) => {
				let Detail =
					String::from_utf8_lossy(&Output.stderr).into_owned();

				dev_log!(
					"update",
					"error: [UpdateManager] copying {:?} failed: {}",
					Bundle,
					Detail
				);

				let _ = tokio::process::Command::new("hdiutil")
					.arg("detach")
					.arg(&MountPoint)
					.output()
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

				let _ = tokio::process::Command::new("hdiutil")
					.arg("detach")
					.arg(&MountPoint)
					.output()
					.await;

				return Err(AirError::Internal(format!(
					"cp is unavailable: {}",
					Error
				)));
			},
		}

		match tokio::process::Command::new("hdiutil")
			.arg("detach")
			.arg(&MountPoint)
			.output()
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
