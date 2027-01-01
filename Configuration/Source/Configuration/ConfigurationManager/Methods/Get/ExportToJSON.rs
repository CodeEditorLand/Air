impl ConfigurationConfigurationManager {

	/// Serialise `config` to pretty JSON.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation fails.
	pub fn ExportToJSON(config:&AirConfig) -> Result<String> {
		serde_json::to_string_pretty(config).map_err(|e| {
			AirError::Configuration(format!("Failed to export to JSON: {}", e))
		})
	}
}

use std::{env, path::{Path, PathBuf}};

use serde::{Deserialize, Serialize};

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::{
			Default::{
				AuthConfig::AuthConfiguration as AuthConfig,
				gRPCConfig::gRPCConfiguration as gRPCConfig,
			},
			Default2::UpdateConfig::UpdateConfiguration as UpdateConfig,
			Default3::DownloadConfig::DownloadConfiguration as DownloadConfig,
			Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
			Default5::LoggingConfig::LoggingConfiguration as LoggingConfig,
			Default6::PerformanceConfig::PerformanceConfiguration as PerformanceConfig,
			ConfigurationAirConfiguration as AirConfig,
		},
		ConfigurationManager::{ExportToJSON::Fn as ExportToJSON, ConfigurationConfigurationManager},
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};

