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
	/// Roll back to the version captured in `<backup_info>`.
	///
	/// Verifies the backup checksum, restores the executable, then replaces the
	/// config and data directories from the backup. Every restore step is
	/// checked: a failure to replace the executable, remove an existing
	/// directory or copy a directory returns `Err` instead of being ignored.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the backup checksum does not match or
	/// the executable cannot be replaced, and `AirError::FileSystem` when the
	/// current executable path or backup executable cannot be resolved, or a
	/// config/data directory cannot be removed or copied.
	pub async fn RollbackToBackup(
		&self,

		backup_info:&RollbackState,
	) -> Result<()> {
		dev_log!(
			"update",
			"[UpdateManager] Rolling back to version: {} from: {:?}",
			backup_info.version,
			backup_info.backup_path
		);

		// Verify backup integrity
		let current_checksum =
			self.CalculateFileChecksum(&backup_info.backup_path).await?;

		if current_checksum != backup_info.checksum {
			return Err(AirError::Internal(format!(
				"Backup integrity check failed: expected {}, got {}",
				backup_info.checksum, current_checksum
			)));
		}

		// Get application executable path
		let exe_path = std::env::current_exe().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to get executable path: {}",
				e
			))
		})?;

		let backup_exe =
			backup_info.backup_path.join(A!(exe_path.file_name() |> Default));

		A!(Guard(
			backup_exe.exists(),
			AirError::FileSystem("Backup executable not found".to_string())
		));

		// Restore executable from backup. A failure here must not be reported
		// as a successful rollback: on Windows the running image may be locked,
		// so the caller has to know the executable was not restored.
		match tokio::fs::copy(&backup_exe, &exe_path).await {
			Ok(_) => {
				dev_log!(
					"update",
					"[UpdateManager] Executable restored from backup"
				);
			},

			Err(e) => {
				dev_log!(
					"update",
					"error: [UpdateManager] Failed to restore executable: {}",
					e
				);

				return Err(AirError::Internal(format!(
					"Failed to restore executable {:?} from {:?}: {}",
					exe_path, backup_exe, e
				)));
			},
		}

		// Restore configuration files
		let backup_config = backup_info.backup_path.join("config");

		if backup_config.exists() {
			let config_dirs = vec![
				A!(dirs::config_dir() |> Default).join("FIDDEE"),
				A!(dirs::home_dir() |> Default).join(".config/land"),
			];

			for config_dir in config_dirs {
				// Remove existing config and restore from backup
				if config_dir.exists() {
					tokio::fs::remove_dir_all(&config_dir).await.map_err(
						|e| {
							AirError::FileSystem(format!(
								"Failed to remove config directory {:?}: {}",
								config_dir, e
							))
						},
					)?;
				}

				Self::CopyDirectoryRecursive(&backup_config, &config_dir)
					.await?;

				dev_log!(
					"update",
					"[UpdateManager] Restored config directory: {:?}",
					config_dir
				);
			}
		}

		// Restore data directories
		let backup_data = backup_info.backup_path.join("data");

		if backup_data.exists() {
			let data_dirs = vec![
				A!(dirs::data_local_dir() |> Default).join("FIDDEE"),
				A!(dirs::home_dir() |> Default).join(".local/share/land"),
			];

			for data_dir in data_dirs {
				// Remove existing data and restore from backup
				if data_dir.exists() {
					tokio::fs::remove_dir_all(&data_dir).await.map_err(
						|e| {
							AirError::FileSystem(format!(
								"Failed to remove data directory {:?}: {}",
								data_dir, e
							))
						},
					)?;
				}

				Self::CopyDirectoryRecursive(&backup_data, &data_dir).await?;

				dev_log!(
					"update",
					"[UpdateManager] Restored data directory: {:?}",
					data_dir
				);
			}
		}

		dev_log!(
			"update",
			"[UpdateManager] Rollback to version {} completed",
			backup_info.version
		);

		Ok(())
	}
}
