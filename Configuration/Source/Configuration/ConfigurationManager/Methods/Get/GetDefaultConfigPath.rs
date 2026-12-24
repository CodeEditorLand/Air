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
