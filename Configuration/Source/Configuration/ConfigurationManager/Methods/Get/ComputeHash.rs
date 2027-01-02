//! # Configuration::ConfigurationManager::Methods::Get::ComputeHash: return the lowercase hex SHA-256 of the pretty TOML serialisation of `config`

impl ConfigurationConfigurationManager {
	/// Return the lowercase hex SHA-256 of the pretty TOML serialisation of
	/// `config`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `config` cannot be serialised.
	pub fn ComputeHash(config: &AirConfig) -> Result<String> {
		let config_str = toml::to_string_pretty(config).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize config: {}",
				e
			))
		})?;

		Ok(Hosted::Digest::Bytes::Fn(config_str.as_bytes()))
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
