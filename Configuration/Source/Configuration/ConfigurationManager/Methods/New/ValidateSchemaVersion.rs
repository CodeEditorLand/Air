//! # Configuration::ConfigurationManager::Methods::New::ValidateSchemaVersion: check that `version` is three non-empty digit groups joined by `.`

impl ConfigurationConfigurationManager {
	/// Check that `version` is three non-empty digit groups joined by `.`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `version` contains anything
	/// other than digits and dots, has a part count other than three, or has
	/// an empty part.
	pub(crate) fn ValidateSchemaVersion(&self, version: &str) -> Result<()> {
		A!(Guard(
			version.chars().all(|c| c.is_digit(10) || c == '.'),
			AirError::Configuration(format!(
				"Invalid schema version '{}': must be in format X.Y.Z",
				version
			))
		));

		let parts: Vec<&str> = version.split('.').collect();

		if parts.len() != 3 {
			return Err(AirError::Configuration(format!(
				"Invalid schema version '{}': must have 3 parts (X.Y.Z)",
				version
			)));
		}

		for (i, part) in parts.iter().enumerate() {
			if part.is_empty() {
				return Err(AirError::Configuration(format!(
					"Invalid schema version '{}': part {} is empty",
					version,
					i + 1
				)));
			}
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
