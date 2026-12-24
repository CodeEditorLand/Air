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
	/// Platform-specific update installation for Linux (DEB)
	#[cfg(all(target_os = "linux", feature = "deb"))]
	async fn ApplyLinuxDebUpdate(&self, file_path:&Path) -> Result<()> {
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

		let Installer = std::env::var("LAND_DEB_INSTALLER")
			.unwrap_or_else(|_| "pkexec".to_string());

		match tokio::process::Command::new(&Installer)
			.arg("dpkg")
			.arg("-i")
			.arg(file_path)
			.output()
			.await
		{
			Ok(Output) if Output.status.success() => {
				dev_log!(
					"update",
					"[UpdateManager] DEB update installed: {:?}",
					file_path
				);

				Ok(())
			},

			Ok(Output) => {
				dev_log!(
					"update",
					"error: [UpdateManager] '{} dpkg -i' failed: {}; package \
					 remains staged at {:?}",
					Installer,
					String::from_utf8_lossy(&Output.stderr),
					file_path
				);

				Err(AirError::Internal(format!(
					"'{} dpkg -i' failed: {}",
					Installer,
					String::from_utf8_lossy(&Output.stderr)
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
