//! # Configuration::ConfigurationManager::Methods::New::SaveConfiguration: validate `config`, back up the existing file when backup is on, then write pretty TOML through the shared `Hosted::File::Port::Local::Atomic_Replace` operation

impl ConfigurationConfigurationManager {
	/// Validate `config`, back up the existing file when backup is on, then
	/// write pretty TOML through the shared
	/// `Hosted::File::Port::Local::Atomic_Replace` operation (sibling temporary
	/// + rename). Parent directories are created when missing.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when validation or serialisation
	/// fails, and `AirError::FileSystem`-style `Configuration` errors when the
	/// backup, directory creation, temp write or rename fails.
	pub async fn SaveConfiguration(&self, config: &AirConfig) -> Result<()> {
		// Validate before saving
		self.ValidateConfiguration(config)?;

		let ConfigPath = self.GetConfigPath()?;

		// Create backup if enabled and file exists
		if self.EnableBackup && ConfigPath.exists() {
			self.BackupConfiguration(&ConfigPath).await?;
		}

		let content = A!(Configuration(
			toml::to_string_pretty(config),
			"Failed to serialize config"
		))?;

		Hosted::File::Port::Async::Adapter::New(
			Hosted::File::Port::Local::PortLocal::New(),
		)
		.Atomic_Replace(&ConfigPath, content.as_bytes())
		.await
		.map_err(|Error| {
			AirError::Configuration(format!(
				"Failed to save config file '{}': {}",
				ConfigPath.display(),
				Error
			))
		})?;

		dev_log!("config", "Configuration saved to: {}", ConfigPath.display());

		Ok(())
	}
}

use std::{
	env,
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use Hosted::File::Port::{Async, Async::PortAsync as _, Local};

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
