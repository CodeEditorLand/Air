impl Struct {
	/// Copy `config_path` into the backup directory as
	/// `<stem>_config_<YYYYMMDD_HHMMSS>.toml.bak`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `BackupDir` is `None` or the
	/// directory creation or copy fails.
	pub(crate) async fn BackupConfiguration(&self, config_path:&Path) -> Result<()> {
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
