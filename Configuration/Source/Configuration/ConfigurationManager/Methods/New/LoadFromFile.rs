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
