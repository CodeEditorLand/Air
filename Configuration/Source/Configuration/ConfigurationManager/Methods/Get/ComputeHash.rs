impl Struct {
	/// Return the lowercase hex SHA-256 of the pretty TOML serialisation of
	/// `config`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `config` cannot be serialised.
	pub fn ComputeHash(config:&AirConfig) -> Result<String> {
		let config_str = toml::to_string_pretty(config).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize config: {}",
				e
			))
		})?;

		let mut hasher = sha2::Sha256::new();

		hasher.update(config_str.as_bytes());

		Ok(hex::encode(hasher.finalize()))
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
use crate::Configuration::ConfigurationManager::Struct;
