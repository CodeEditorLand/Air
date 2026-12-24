impl Struct {
	/// Read and parse the TOML configuration at `path`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the file cannot be read or is
	/// not valid TOML for `AirConfig`.
	pub(crate) async fn LoadFromFile(&self, path:&Path) -> Result<AirConfig> {
		let content = tokio::fs::read_to_string(path).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to read config file '{}': {}",
				path.display(),
				e
			))
		})?;

		// Type validation is done by serde automatically
		dev_log!("config", "Configuration file parsed successfully");

		Ok({
			let Eliminated:AirConfig =
				toml::from_str(&content).map_err(|e| {
					AirError::Configuration(format!(
						"Failed to parse TOML config file '{}': {}",
						path.display(),
						e
					))
				})?;

			Eliminated
		})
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
