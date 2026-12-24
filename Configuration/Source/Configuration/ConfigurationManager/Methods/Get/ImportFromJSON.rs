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
use crate::Configuration::ConfigurationManager::ImportFromJSON::Fn as ImportFromJSON;
use crate::Configuration::ConfigurationManager::New::Fn as New;
use crate::Configuration::ConfigurationManager::Struct;
