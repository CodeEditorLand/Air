//! # Configuration::ConfigurationManager::Methods::New::ValidateProfile: check that `profile` is one of `dev`, `staging`, `prod` or `custom`

impl ConfigurationConfigurationManager {
	/// Check that `profile` is one of `dev`, `staging`, `prod` or `custom`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for any other value.
	pub(crate) fn ValidateProfile(&self, profile: &str) -> Result<()> {
		let ValidProfiles = ["dev", "staging", "prod", "custom"];

		A!(Guard(
			ValidProfiles.contains(&profile),
			AirError::Configuration(format!(
				"Invalid profile '{}': must be one of: {}",
				profile,
				ValidProfiles.join(", ")
			))
		));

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
