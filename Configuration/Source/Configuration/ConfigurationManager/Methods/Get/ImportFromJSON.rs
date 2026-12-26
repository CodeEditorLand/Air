impl Struct {

	/// Deserialise `json_str` into a configuration, then validate it with
	/// `SchemaValidate` and `ValidateConfiguration`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `json_str` is not valid JSON for
	/// `AirConfig` or when validation fails.
	pub fn ImportFromJSON(json_str:&str) -> Result<AirConfig> {
		let config:AirConfig = serde_json::from_str(json_str).map_err(|e| {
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
		ConfigurationManager::{
			ImportFromJSON::Fn as ImportFromJSON,
			New::Fn as New,
			Struct,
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
