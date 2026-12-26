impl Struct {

	/// Check the logging section: `Level` in `trace|debug|info|warn|error`, a
	/// non-empty `FilePath` that passes `ValidatePath`, `MaxFileSizeMb` in
	/// `[1, 1000]` and `MaxFiles` in `[1, 50]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	pub(crate) fn ValidateLoggingConfig(
		&self,

		logging:&LoggingConfig,
	) -> Result<()> {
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
