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

use std::{
	collections::HashMap,
	env,
	path::{Path, PathBuf},
};

use sha2::Digest;

use serde::{Deserialize, Serialize};

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::{
			Default::{
				AuthConfig::Struct as AuthConfig,
				GRPCConfig::Struct as gRPCConfig,
			},
			Default2::UpdateConfig::Struct as UpdateConfig,
			Default3::DownloadConfig::Struct as DownloadConfig,
			Default4::IndexingConfig::Struct as IndexingConfig,
			Default5::LoggingConfig::Struct as LoggingConfig,
			Default6::PerformanceConfig::Struct as PerformanceConfig,
			Struct as AirConfig,
		},
		ConfigurationManager::Struct,
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};
