//! # Configuration::ConfigurationManager::Methods::Is::ConfigPath: return the configuration path this manager reads and writes: the explicit path when one was set, else `<config_dir>/Air/Air.toml`

impl ConfigurationConfigurationManager {
	/// Return the configuration path this manager reads and writes: the
	/// explicit path when one was set, else `<config_dir>/Air/Air.toml`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the default path cannot be
	/// resolved.
	pub fn ConfigPath(&self) -> Result<PathBuf> { self.GetConfigPath() }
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
