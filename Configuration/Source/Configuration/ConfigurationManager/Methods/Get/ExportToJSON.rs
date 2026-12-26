impl Struct {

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
		ConfigurationManager::{ExportToJSON::Fn as ExportToJSON, Struct},
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};
