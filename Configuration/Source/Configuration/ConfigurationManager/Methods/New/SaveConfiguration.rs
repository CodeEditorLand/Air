impl Struct {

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
	pub async fn SaveConfiguration(&self, config:&AirConfig) -> Result<()> {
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

		let Port = Hosted::File::Port::Async::Adapter::New(
			Hosted::File::Port::Local::Struct::New(),
		);

		Port.Atomic_Replace(&ConfigPath, content.as_bytes()).await.map_err(
			|Error| {
				AirError::Configuration(format!(
					"Failed to save config file '{}': {}",

					ConfigPath.display(),

					Error
				))
			},
		)?;

		dev_log!("config", "Configuration saved to: {}", ConfigPath.display());

		Ok(())
	}
}

use std::{
	collections::HashMap,
	env,
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use Hosted::File::Port::{Async, Async::Trait as _, Local};

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::{
			Default::{
				AuthConfig::Struct as AuthConfig,
				gRPCConfig::Struct as gRPCConfig,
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
