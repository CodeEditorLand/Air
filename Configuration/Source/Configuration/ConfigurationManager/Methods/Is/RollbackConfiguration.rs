//! # Configuration::ConfigurationManager::Methods::Is::RollbackConfiguration: copy the most recently modified entry in the backup directory over the configuration path and return that backup's path

impl ConfigurationConfigurationManager {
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

		let mut most_recent: Option<(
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
	env,
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::{
			ConfigurationAirConfiguration as AirConfig,
			Default::{
				AuthConfig::AuthConfiguration as AuthConfig,
				gRPCConfig::gRPCConfiguration as gRPCConfig,
			},
			Default2::UpdateConfig::UpdateConfiguration as UpdateConfig,
			Default3::DownloadConfig::DownloadConfiguration as DownloadConfig,
			Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
			Default5::LoggingConfig::LoggingConfiguration as LoggingConfig,
			Default6::PerformanceConfig::PerformanceConfiguration as PerformanceConfig,
		},
		ConfigurationManager::ConfigurationConfigurationManager,
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};
