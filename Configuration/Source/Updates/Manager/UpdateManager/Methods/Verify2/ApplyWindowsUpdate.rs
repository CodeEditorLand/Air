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
	/// Platform-specific update installation for Windows
	#[cfg(target_os = "windows")]
	async fn ApplyWindowsUpdate(&self, file_path:&Path) -> Result<()> {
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

		let Updater = std::env::var("LAND_WINDOWS_UPDATER")
			.unwrap_or_else(|_| "updater.exe".to_string());

		// The updater must outlive this process to replace running files, so
		// spawn it and return without waiting for it.
		match tokio::process::Command::new(&Updater)
			.arg("--install")
			.arg(file_path)
			.spawn()
		{
			Ok(mut Child) => {
				dev_log!(
					"update",
					"[UpdateManager] Windows updater started (pid {:?})",
					Child.id()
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
