//! # Configuration::ConfigurationManager::Methods::Validateg::ValidateIndexingConfig: check the indexing section: enabled index directory via `ValidatePath`, non-empty `FileTypes`, `MaxFileSizeMb` in `[1, 1024]` and `UpdateIntervalMinutes` in `[1, 1440]`

impl ConfigurationConfigurationManager {
	/// Check the indexing section: when enabled, a non-empty index directory
	/// that passes `ValidatePath`, and a non-empty `FileTypes` list with no
	/// empty pattern; `MaxFileSizeMb` in `[1, 1024]` and
	/// `UpdateIntervalMinutes` in `[1, 1440]`.
	///
	/// A file-type pattern without `*` is logged as a warning, not refused.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	pub(crate) fn ValidateIndexingConfig(
		&self,

		indexing: &IndexingConfig,
	) -> Result<()> {
		if indexing.Enabled {
			if indexing.IndexDirectory.is_empty() {
				return Err(AirError::Configuration(
					"Index directory cannot be empty when indexing is enabled"
						.to_string(),
				));
			}

			// Validate path for security
			self.ValidatePath(&indexing.IndexDirectory)?;

			// Validate FileTypes is not empty
			if indexing.FileTypes.is_empty() {
				return Err(AirError::Configuration(
					"File types to index cannot be empty when indexing is \
					 enabled"
						.to_string(),
				));
			}

			// Validate each file type pattern
			for FileType in &indexing.FileTypes {
				if FileType.is_empty() {
					return Err(AirError::Configuration(
						"File type pattern cannot be empty".to_string(),
					));
				}

				if !FileType.contains('*') {
					dev_log!(
						"config",
						"warn: File type pattern '{}' does not contain \
						 wildcards, may not match as expected",
						FileType
					);
				}
			}
		}

		// Validate MaxFileSizeMb range [1, 1024]
		if indexing.MaxFileSizeMb < 1 {
			return Err(AirError::Configuration(format!(
				"Max file size {} MB is below minimum (1 MB)",
				indexing.MaxFileSizeMb
			)));
		}

		if indexing.MaxFileSizeMb > 1024 {
			return Err(AirError::Configuration(format!(
				"Max file size {} MB exceeds maximum (1024 MB = 1 GB)",
				indexing.MaxFileSizeMb
			)));
		}

		// Validate UpdateIntervalMinutes range [1, 1440]
		if indexing.UpdateIntervalMinutes < 1 {
			return Err(AirError::Configuration(format!(
				"Index update interval {} minutes is below minimum (1 minute)",
				indexing.UpdateIntervalMinutes
			)));
		}

		if indexing.UpdateIntervalMinutes > 1440 {
			return Err(AirError::Configuration(format!(
				"Index update interval {} minutes exceeds maximum (1440 \
				 minutes = 1 day)",
				indexing.UpdateIntervalMinutes
			)));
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
