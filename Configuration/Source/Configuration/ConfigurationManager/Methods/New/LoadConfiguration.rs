//! # Configuration::ConfigurationManager::Methods::New::LoadConfiguration: load configuration from the file, environment overrides and defaults

impl ConfigurationConfigurationManager {
	/// Load configuration from the file, environment overrides and defaults.
	///
	/// Priority is: code defaults, then the configuration file when it exists,
	/// then environment variables with the configured prefix. The result is
	/// passed through `SchemaValidate` and `ValidateConfiguration`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the file cannot be read or
	/// parsed, an override cannot be parsed, or validation fails;
	/// `AirError::FileSystem` is not produced here.
	pub async fn LoadConfiguration(&self) -> Result<AirConfig> {
		// Start with default configuration
		let mut config = AirConfig::default();

		// Try to load from specified or default path
		let ConfigPath = self.GetConfigPath()?;

		if ConfigPath.exists() {
			dev_log!(
				"config",
				"Loading configuration from: {}",
				ConfigPath.display()
			);

			config = self.LoadFromFile(&ConfigPath).await?;
		} else {
			dev_log!("config", "No configuration file found, using defaults");
		}

		// Apply environment variable overrides
		self.ApplyEnvironmentOverrides(&mut config)?;

		// Schema validation
		self.SchemaValidate(&config)?;

		// Validate all configuration values
		self.ValidateConfiguration(&config)?;

		dev_log!(
			"config",
			"Configuration loaded successfully (profile: {})",
			config.Profile
		);

		Ok(config)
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
