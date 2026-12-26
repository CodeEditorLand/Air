impl Struct {

	/// Check that `version` is three non-empty digit groups joined by `.`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `version` contains anything
	/// other than digits and dots, has a part count other than three, or has
	/// an empty part.
	pub(crate) fn ValidateSchemaVersion(&self, version:&str) -> Result<()> {
		A!(Guard(
			version.chars().all(|c| c.is_digit(10) || c == '.'),

			AirError::Configuration(format!(
				"Invalid schema version '{}': must be in format X.Y.Z",

				version
			))
		));

		let parts:Vec<&str> = version.split('.').collect();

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
