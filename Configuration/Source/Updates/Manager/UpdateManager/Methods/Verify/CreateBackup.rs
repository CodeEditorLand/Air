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
	/// Create a timestamped backup of the executable, config directories and
	/// data directories, and return its rollback record.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when a directory cannot be created or
	/// files cannot be copied, and propagates `CalculateFileChecksum`'s error
	/// when the backup path cannot be read.
	async fn CreateBackup(&self, version:&str) -> Result<RollbackState> {
		let timestamp = chrono::Utc::now();

		let backup_dir_name =
			format!("backup-{}-{}", version, timestamp.format("%Y%m%d_%H%M%S"));

		let backup_path =
			self.LiveBackupDirectory().await?.join(&backup_dir_name);

		dev_log!(
			"update",
			"[UpdateManager] Creating backup: {}",
			backup_dir_name
		);

		// Create backup directory
		tokio::fs::create_dir_all(&backup_path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create backup directory: {}",
				e
			))
		})?;

		// Get application executable path
		let exe_path = std::env::current_exe().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to get executable path: {}",
				e
			))
		})?;

		// Copy executable to backup
		let backup_exe = backup_path.join(A!(exe_path.file_name() |> Default));

		tokio::fs::copy(&exe_path, &backup_exe).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to backup executable: {}", e))
		})?;

		// Backup additional components
		// Configuration files
		let config_dirs = vec![
			A!(dirs::config_dir() |> Default).join("FIDDEE"),
			A!(dirs::home_dir() |> Default).join(".config/land"),
		];

		for config_dir in config_dirs {
			if config_dir.exists() {
				let backup_config = backup_path.join("config");

				tokio::fs::create_dir_all(&backup_config).await.map_err(
					|e| {
						AirError::FileSystem(format!(
							"Failed to create backup config directory: {}",
							e
						))
					},
				)?;

				Self::CopyDirectoryRecursive(&config_dir, &backup_config)
					.await?;

				dev_log!(
					"update",
					"[UpdateManager] Backed up config directory: {:?}",
					config_dir
				);
			}
		}

		// Data directories
		let data_dirs = vec![
			A!(dirs::data_local_dir() |> Default).join("FIDDEE"),
			A!(dirs::home_dir() |> Default).join(".local/share/land"),
		];

		for data_dir in data_dirs {
			if data_dir.exists() {
				let backup_data = backup_path.join("data");

				tokio::fs::create_dir_all(&backup_data).await.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to create backup data directory: {}",
						e
					))
				})?;

				Self::CopyDirectoryRecursive(&data_dir, &backup_data).await?;

				dev_log!(
					"update",
					"[UpdateManager] Backed up data directory: {:?}",
					data_dir
				);
			}
		}

		// Calculate checksum of backup for verification during rollback
		let checksum = self.CalculateFileChecksum(&backup_path).await?;

		dev_log!(
			"update",
			"[UpdateManager] Backup created at: {:?}",
			backup_path
		);

		Ok(RollbackState {
			backup_path,
			checksum,
			timestamp,
			version:version.to_string(),
		})
	}
}
