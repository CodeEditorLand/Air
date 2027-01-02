//! # Configuration::ConfigurationManager::Methods::Validateg::ValidatePath: reject a path that is empty, contains `..`, starts with `\\` or `//`, or contains a NUL byte

impl ConfigurationConfigurationManager {
	/// Reject a path that is empty, contains `..`, starts with `\\` or `//`,
	/// or contains a NUL byte.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` naming the rejected form. Does not
	/// expand `~`, check existence or require an absolute path.
	pub fn ValidatePath(&self, path: &str) -> Result<()> {
		if path.is_empty() {
			return Err(AirError::Configuration(
				"Path cannot be empty".to_string(),
			));
		}

		// Check for path traversal attempts
		if path.contains("..") {
			return Err(AirError::Configuration(format!(
				"Path '{}' contains '..' which is not allowed for security \
				 reasons",
				path
			)));
		}

		// Reject UNC/network path prefixes.
		if path.starts_with("\\\\") || path.starts_with("//") {
			return Err(AirError::Configuration(format!(
				"Path '{}' uses UNC/network path format which may not be \
				 supported",
				path
			)));
		}

		// Validate that the path doesn't contain null bytes
		if path.contains('\0') {
			return Err(AirError::Configuration(
				"Path contains null bytes which is not allowed".to_string(),
			));
		}

		Ok(())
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
