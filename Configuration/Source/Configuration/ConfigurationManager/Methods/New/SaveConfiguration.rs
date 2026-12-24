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

impl Struct {
	/// Validate `config`, back up the existing file when backup is on, then
	/// write pretty TOML to a `.tmp` sibling and rename it over the config
	/// path. Parent directories are created when missing.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when validation or serialisation
	/// fails, and `AirError::FileSystem`-style `Configuration` errors when the
	/// backup, directory creation, temp write or rename fails.
	pub async fn SaveConfiguration(&self, config:&AirConfig) -> Result<()> {
		// Validate before saving
		self.ValidateConfiguration(config)?;

		let ConfigPath = self.GetConfigPath()?;

		// Create backup if enabled and file exists
		if self.EnableBackup && ConfigPath.exists() {
			self.BackupConfiguration(&ConfigPath).await?;
		}

		// Create parent directory if it doesn't exist
		match ConfigPath.parent() {
			Some(parent) => {
				A!(Configuration_Formatted(
					tokio::fs::create_dir_all(parent).await,
					"Failed to create config directory '{}': {}",
					parent.display()
				))?;
			},

			None => {},
		}

		// Atomic write: write to temp file, then rename
		let TempPath = ConfigPath.with_extension("tmp");

		let content = A!(Configuration(
			toml::to_string_pretty(config),
			"Failed to serialize config"
		))?;

		A!(Configuration_Formatted(
			tokio::fs::write(&TempPath, content).await,
			"Failed to write temp config file '{}': {}",
			TempPath.display()
		))?;

		// Atomic rename
		A!(Configuration_Formatted(
			tokio::fs::rename(&TempPath, &ConfigPath).await,
			"Failed to rename temp config to '{}': {}",
			ConfigPath.display()
		))?;

		dev_log!("config", "Configuration saved to: {}", ConfigPath.display());

		Ok(())
	}
}
