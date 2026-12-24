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
	/// Serialise `config` to JSON, check that the result is an object and
	/// validate it against the generated Draft-07 schema.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation fails, the
	/// result is not a JSON object, or schema validation reports a
	/// violation (the violations are joined into the message).
	pub(crate) fn SchemaValidate(&self, config:&AirConfig) -> Result<()> {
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
