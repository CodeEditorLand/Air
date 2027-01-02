//! # Configuration::ConfigurationManager::Methods::Get::ImportFromJSON: deserialise `json_str` into a configuration, then validate it with `SchemaValidate` and `ValidateConfiguration`

impl ConfigurationConfigurationManager {
	/// Deserialise `json_str` into a configuration, then validate it with
	/// `SchemaValidate` and `ValidateConfiguration`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `json_str` is not valid JSON for
	/// `AirConfig` or when validation fails.
	pub fn ImportFromJSON(json_str: &str) -> Result<AirConfig> {
		let config: AirConfig =
			serde_json::from_str(json_str).map_err(|e| {
				AirError::Configuration(format!(
					"Failed to import from JSON: {}",
					e
				))
			})?;

		let manager = Self::New(None)?;

		manager.SchemaValidate(&config)?;

		manager.ValidateConfiguration(&config)?;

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
		ConfigurationManager::{
			ConfigurationConfigurationManager,
			ImportFromJSON::Fn as ImportFromJSON,
			New::Fn as New,
		},
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};
