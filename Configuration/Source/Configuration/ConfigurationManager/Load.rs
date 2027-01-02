//! # Configuration::ConfigurationManager::Load: load the configuration at `config_path` by creating a temporary manager and a temporary Tokio runtime and blocking on `LoadConfiguration`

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
/// `Hosted::Execution::Runtime::Block_On_Owned` cannot start a runtime there.
pub fn Fn(config_path: &std::path::Path) -> Result<AirConfig> {
	// Create a temporary manager to load from the given path
	let path_str = config_path.to_str().map(|s| s.to_string());

	let manager = ConfigurationConfigurationManager::New(path_str)?;

	let rt = Hosted::Execution::Runtime::Build(
		Hosted::Execution::Topology::Topology::Maintain().Tokio,
	)
	.map_err(|e| {
		AirError::Configuration(format!(
			"Failed to create tokio runtime: {}",
			e
		))
	})?;

	Hosted::Execution::Runtime::Block_On_Owned(&rt, manager.LoadConfiguration())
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
		ConfigurationManager::{
			ConfigurationConfigurationManager,
			New::Fn as New,
		},
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};
