impl Struct {

	/// Return the configured path, or the default path when none was set.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the default path cannot be
	/// resolved (`GetDefaultConfigPath`).
	pub(crate) fn GetConfigPath(&self) -> Result<PathBuf> {
		match self.ConfigPath {
			Some(ref path) => Ok(path.clone()),

			None => Self::GetDefaultConfigPath(),
		}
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
