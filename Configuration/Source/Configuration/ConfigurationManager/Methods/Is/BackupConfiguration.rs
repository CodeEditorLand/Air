//! # Configuration::ConfigurationManager::Methods::Is::BackupConfiguration: copy `config_path` into the backup directory as `<stem>_config_<YYYYMMDD_HHMMSS>.toml.bak`

impl ConfigurationConfigurationManager {
	/// Copy `config_path` into the backup directory as
	/// `<stem>_config_<YYYYMMDD_HHMMSS>.toml.bak`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `BackupDir` is `None` or the
	/// directory creation or copy fails.
	pub(crate) async fn BackupConfiguration(
		&self,

		config_path: &Path,
	) -> Result<()> {
		let backup_dir = self.BackupDir.as_ref().ok_or_else(|| {
			AirError::Configuration(
				"Backup directory not configured".to_string(),
			)
		})?;

		// Create backup directory if it doesn't exist
		tokio::fs::create_dir_all(backup_dir).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to create backup directory '{}': {}",
				backup_dir.display(),
				e
			))
		})?;

		// Generate backup filename with timestamp
		let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");

		let backup_filename = format!(
			"{}_config_{}.toml.bak",
			config_path
				.file_stem()
				.and_then(|s| s.to_str())
				.unwrap_or("config"),
			timestamp
		);

		let backup_path = backup_dir.join(&backup_filename);

		// Copy current config to backup
		tokio::fs::copy(config_path, &backup_path).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to create backup '{}': {}",
				backup_path.display(),
				e
			))
		})?;

		dev_log!(
			"config",
			"Configuration backed up to: {}",
			backup_path.display()
		);

		Ok(())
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
