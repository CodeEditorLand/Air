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
	/// Expand a leading `~` against the home directory and return the path.
	/// Any other path is returned unchanged; no environment variables or
	/// canonicalisation are applied.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `path` is empty or the home
	/// directory cannot be determined.
	pub fn ExpandPath(path:&str) -> Result<PathBuf> {
		if path.is_empty() {
			return Err(AirError::Configuration(
				"Cannot expand empty path".to_string(),
			));
		}

		if path.starts_with('~') {
			let home = dirs::home_dir().ok_or_else(|| {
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
