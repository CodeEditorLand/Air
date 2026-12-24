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
use crate::Configuration::ConfigurationManager::New::Fn as New;
use crate::Configuration::ConfigurationManager::Struct;
