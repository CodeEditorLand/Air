impl Struct {
	/// Check the updates section: when enabled, a non-empty `UpdateServerURL`
	/// starting with `https://` and passing `IsValidURL`; `CheckIntervalHours`
	/// in `[1, 168]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	pub(crate) fn ValidateUpdateConfig(&self, updates:&UpdateConfig) -> Result<()> {
		if updates.Enabled {
			// Validate update server URL
			if updates.UpdateServerURL.is_empty() {
				return Err(AirError::Configuration(
					"Update server URL cannot be empty when updates are \
					 enabled"
						.to_string(),
				));
			}

			// Must be HTTPS for security
			A!(Guard(
				updates.UpdateServerURL.starts_with("https://"),
				AirError::Configuration(format!(
					"Update server URL must use HTTPS, got: {}",
					updates.UpdateServerURL
				))
			));

			// Validate URL format
			A!(Guard(
				Self::IsValidURL(&updates.UpdateServerURL),
				AirError::Configuration(format!(
					"Invalid update server URL '{}'",
					updates.UpdateServerURL
				))
			));
		}

		// Validate CheckIntervalHours range [1, 168]
		if updates.CheckIntervalHours < 1 {
			return Err(AirError::Configuration(format!(
				"Update check interval {} hours is below minimum (1 hour)",
				updates.CheckIntervalHours
			)));
		}

		if updates.CheckIntervalHours > 168 {
			return Err(AirError::Configuration(format!(
				"Update check interval {} hours exceeds maximum (168 hours = \
				 1 week)",
				updates.CheckIntervalHours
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
