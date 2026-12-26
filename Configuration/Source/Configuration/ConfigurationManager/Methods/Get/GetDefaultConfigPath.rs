impl Struct {

	/// Return `<config_dir>/Air/Air.toml` from `dirs::config_dir()` and
	/// `DefaultConfigFile`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the config directory cannot be
	/// determined.
	pub(crate) fn GetDefaultConfigPath() -> Result<PathBuf> {
		let config_dir = dirs::config_dir().ok_or_else(|| {
			AirError::Configuration(
				"Cannot determine config directory".to_string(),
			)
		})?;

		Ok(config_dir.join("Air").join(DefaultConfigFile))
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
