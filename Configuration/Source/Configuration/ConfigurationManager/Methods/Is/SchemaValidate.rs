//! # Configuration::ConfigurationManager::Methods::Is::SchemaValidate: serialise `config` to JSON, check that the result is an object and validate it against the generated Draft-07 schema

impl ConfigurationConfigurationManager {
	/// Serialise `config` to JSON, check that the result is an object and
	/// validate it against the generated Draft-07 schema.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation fails, the
	/// result is not a JSON object, or schema validation reports a
	/// violation (the violations are joined into the message).
	pub(crate) fn SchemaValidate(&self, config: &AirConfig) -> Result<()> {
		let Schema = GenerateSchema();

		// Convert config to JSON for validation
		let ConfigJSON = serde_json::to_value(config).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize config for schema validation: {}",
				e
			))
		})?;

		// Validate the serialised configuration against the generated schema.
		A!(Guard(
			ConfigJSON.is_object(),
			AirError::Configuration(
				"Configuration must be an object".to_string()
			)
		));

		if let Err(Violations) = ValidateAgainstSchema(&Schema, &ConfigJSON) {
			return Err(AirError::Configuration(format!(
				"Configuration failed schema validation: {}",
				Violations.join("; ")
			)));
		}

		dev_log!("config", "Schema validation passed");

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
