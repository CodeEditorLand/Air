//! # Configuration::ConfigurationManager::Methods::New::LoadFromFile: read and parse the TOML configuration at `path`

impl ConfigurationConfigurationManager {
	/// Read and parse the TOML configuration at `path`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the file cannot be read or is
	/// not valid TOML for `AirConfig`.
	pub(crate) async fn LoadFromFile(&self, path: &Path) -> Result<AirConfig> {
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
			let Eliminated: AirConfig =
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
