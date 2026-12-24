impl Struct {
	/// Copy the most recently modified entry in the backup directory over the
	/// configuration path and return that backup's path.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the backup directory is not
	/// configured, cannot be read, contains no entries, or the copy fails.
	pub async fn RollbackConfiguration(&self) -> Result<PathBuf> {
		let config_path = self.GetConfigPath()?;

		let backup_dir = self.BackupDir.as_ref().ok_or_else(|| {
			AirError::Configuration(
				"Backup directory not configured".to_string(),
			)
		})?;

		// Find the most recent backup
		let mut backups =
			tokio::fs::read_dir(backup_dir).await.map_err(|e| {
				AirError::Configuration(format!(
					"Failed to read backup directory '{}': {}",
					backup_dir.display(),
					e
				))
			})?;

		let mut most_recent:Option<(
			tokio::fs::DirEntry,
			std::time::SystemTime,
		)> = None;

		while let Some(entry) = backups.next_entry().await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to read backup entry: {}",
				e
			))
		})? {
			let metadata = entry.metadata().await.map_err(|e| {
				AirError::Configuration(format!(
					"Failed to get metadata: {}",
					e
				))
			})?;

			match metadata.modified() {
				Ok(modified) => {
					let Replace = match &most_recent {
						None => true,

						Some((_, Current)) => modified > *Current,
					};

					if Replace {
						most_recent = Some((entry, modified));
					}
				},

				Err(_) => {},
			}
		}

		let (backup_entry, _) = most_recent.ok_or_else(|| {
			AirError::Configuration("No backup files found".to_string())
		})?;

		let backup_path = backup_entry.path();

		// Restore from backup
		tokio::fs::copy(&backup_path, &config_path).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to restore from backup '{}': {}",
				backup_path.display(),
				e
			))
		})?;

		dev_log!(
			"config",
			"Configuration rolled back from: {}",
			backup_path.display()
		);

		Ok(backup_path)
	}
}

use std::{
	collections::HashMap,
	env,
	path::{Path, PathBuf},
};
use sha2::Digest;
use serde::{Deserialize, Serialize};
use crate::AirError;
use crate::DefaultConfigFile;
use crate::Result;
use crate::dev_log;
use crate::Configuration::AirConfiguration::Default::AuthConfig::Struct as AuthConfig;
use crate::Configuration::AirConfiguration::Default3::DownloadConfig::Struct as DownloadConfig;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Configuration::AirConfiguration::Default5::LoggingConfig::Struct as LoggingConfig;
use crate::Configuration::AirConfiguration::Default6::PerformanceConfig::Struct as PerformanceConfig;
use crate::Configuration::AirConfiguration::Struct as AirConfig;
use crate::Configuration::AirConfiguration::Default2::UpdateConfig::Struct as UpdateConfig;
use crate::Configuration::AirConfiguration::Default::GRPCConfig::Struct as gRPCConfig;
use crate::Configuration::Schema::GenerateSchema::Fn as GenerateSchema;
use crate::Configuration::Schema::Validate::Fn as ValidateAgainstSchema;
use crate::Configuration::ConfigurationManager::Struct;
