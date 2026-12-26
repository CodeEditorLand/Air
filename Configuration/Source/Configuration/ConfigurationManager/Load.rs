/// Load the configuration at `config_path` by creating a temporary manager
/// and a temporary Tokio runtime and blocking on `LoadConfiguration`.
///
/// # Errors
///
/// Returns `AirError::Configuration` when the runtime cannot be created or
/// loading fails.
///
/// # Panics
///
/// Panics when called from inside an existing Tokio runtime, because
/// `Runtime::block_on` cannot start a runtime there.
pub fn Fn(config_path:&std::path::Path) -> Result<AirConfig> {

	// Create a temporary manager to load from the given path
	let path_str = config_path.to_str().map(|s| s.to_string());

	let manager = Struct::New(path_str)?;

	let rt = tokio::runtime::Runtime::new().map_err(|e| {
		AirError::Configuration(format!(
			"Failed to create tokio runtime: {}",

			e
		))
	})?;

	rt.block_on(manager.LoadConfiguration())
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
		ConfigurationManager::{New::Fn as New, Struct},
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};
