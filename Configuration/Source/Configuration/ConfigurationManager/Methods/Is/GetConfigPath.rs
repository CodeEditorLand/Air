//! # Configuration::ConfigurationManager::Methods::Is::GetConfigPath: return the configured path, or the default path when none was set

impl ConfigurationConfigurationManager {
	/// Return the configured path, or the default path when none was set.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the default path cannot be
	/// resolved (`GetDefaultConfigPath`).
	pub(crate) fn GetConfigPath(&self) -> Result<PathBuf> {
		match self.ConfigPath {
			Some(ref path) => Ok(path.clone()),

			None => Self::GetDefaultConfigPath(),
		}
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
