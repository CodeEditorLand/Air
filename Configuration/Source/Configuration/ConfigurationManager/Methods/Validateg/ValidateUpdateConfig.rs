//! # Configuration::ConfigurationManager::Methods::Validateg::ValidateUpdateConfig: check the updates section: when enabled, a non-empty `UpdateServerURL` starting with `https://` and passing `IsValidURL`; `CheckIntervalHours` in `[1, 168]`

impl ConfigurationConfigurationManager {
	/// Check the updates section: when enabled, a non-empty `UpdateServerURL`
	/// starting with `https://` and passing `IsValidURL`; `CheckIntervalHours`
	/// in `[1, 168]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	pub(crate) fn ValidateUpdateConfig(
		&self,

		updates: &UpdateConfig,
	) -> Result<()> {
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
