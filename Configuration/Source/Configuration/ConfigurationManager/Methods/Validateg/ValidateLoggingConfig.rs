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
use crate::Configuration::ConfigurationManager::Struct;

impl Struct {
	/// Check the logging section: `Level` in `trace|debug|info|warn|error`, a
	/// non-empty `FilePath` that passes `ValidatePath`, `MaxFileSizeMb` in
	/// `[1, 1000]` and `MaxFiles` in `[1, 50]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	pub(crate) fn ValidateLoggingConfig(&self, logging:&LoggingConfig) -> Result<()> {
		// Validate log level
		let ValidLevels = ["trace", "debug", "info", "warn", "error"];

		A!(Guard(
			ValidLevels.contains(&logging.Level.as_str()),
			AirError::Configuration(format!(
				"Invalid log level '{}': must be one of: {}",
				logging.Level,
				ValidLevels.join(", ")
			))
		));

		// Validate file path if provided
		match logging.FilePath {
			Some(ref FilePath) => {
				if !FilePath.is_empty() {
					self.ValidatePath(FilePath)?;
				}
			},

			None => {},
		}

		// Validate MaxFileSizeMb range [1, 1000]
		if logging.MaxFileSizeMb < 1 {
			return Err(AirError::Configuration(format!(
				"Max log file size {} MB is below minimum (1 MB)",
				logging.MaxFileSizeMb
			)));
		}

		if logging.MaxFileSizeMb > 1000 {
			return Err(AirError::Configuration(format!(
				"Max log file size {} MB exceeds maximum (1000 MB = 1 GB)",
				logging.MaxFileSizeMb
			)));
		}

		// Validate MaxFiles range [1, 50]
		if logging.MaxFiles < 1 {
			return Err(AirError::Configuration(format!(
				"Max log files {} is below minimum (1)",
				logging.MaxFiles
			)));
		}

		if logging.MaxFiles > 50 {
			return Err(AirError::Configuration(format!(
				"Max log files {} exceeds maximum (50)",
				logging.MaxFiles
			)));
		}

		Ok(())
	}
}
