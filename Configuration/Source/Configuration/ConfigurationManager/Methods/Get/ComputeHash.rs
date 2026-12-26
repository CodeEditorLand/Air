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
