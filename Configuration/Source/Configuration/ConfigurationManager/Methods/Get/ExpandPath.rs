//! # Configuration::ConfigurationManager::Methods::Get::ExpandPath: expand a leading `~` against the home directory and return the path

impl ConfigurationConfigurationManager {
	/// Expand a leading `~` against the home directory and return the path.
	/// Any other path is returned unchanged; no environment variables or
	/// canonicalisation are applied.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `path` is empty or the home
	/// directory cannot be determined.
	pub fn ExpandPath(path: &str) -> Result<PathBuf> {
		if path.is_empty() {
			return Err(AirError::Configuration(
				"Cannot expand empty path".to_string(),
			));
		}

		if path.starts_with('~') {
			let home = Hosted::Environment::Home::Platform().ok_or_else(|| {
				AirError::Configuration(
					"Cannot determine home directory".to_string(),
				)
			})?;

			// Remove ~
			let rest = &path[1..];

			if rest.starts_with('/') || rest.starts_with('\\') {
				Ok(home.join(&rest[1..]))
			} else {
				Ok(home.join(rest))
			}
		} else {
			Ok(PathBuf::from(path))
		}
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
