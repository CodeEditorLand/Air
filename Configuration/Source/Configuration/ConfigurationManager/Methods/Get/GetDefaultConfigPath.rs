//! # Configuration::ConfigurationManager::Methods::Get::GetDefaultConfigPath: return `<config_dir>/Air/Air.toml` from `dirs::config_dir()` and `DefaultConfigFile`

impl ConfigurationConfigurationManager {
	/// Return `<config_dir>/Air/Air.toml` from `dirs::config_dir()` and
	/// `DefaultConfigFile`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the config directory cannot be
	/// determined.
	pub(crate) fn GetDefaultConfigPath() -> Result<PathBuf> {
		let config_dir = dirs::config_dir().ok_or_else(|| {
			AirError::Configuration(
				"Cannot determine config directory".to_string(),
			)
		})?;

		Ok(config_dir.join("Air").join(DefaultConfigFile))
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
