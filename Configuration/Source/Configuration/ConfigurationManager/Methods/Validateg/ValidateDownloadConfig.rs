impl Struct {

	/// Check the downloader section: when enabled, a non-empty cache directory
	/// that passes `ValidatePath`; `MaxConcurrentDownloads` in `[1, 50]`,
	/// `DownloadTimeoutSecs` in `[10, 3600]` and `MaxRetries` at most 10.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	pub(crate) fn ValidateDownloadConfig(
		&self,

		downloader:&DownloadConfig,
	) -> Result<()> {
		if downloader.Enabled {
			if downloader.CacheDirectory.is_empty() {
				return Err(AirError::Configuration(
					"Download cache directory cannot be empty when downloader \
					 is enabled"
						.to_string(),
				));
			}

			// Validate path for security
			self.ValidatePath(&downloader.CacheDirectory)?;
		}

		// Validate MaxConcurrentDownloads range [1, 50]
		if downloader.MaxConcurrentDownloads < 1 {
			return Err(AirError::Configuration(format!(
				"Max concurrent downloads {} is below minimum (1)",

				downloader.MaxConcurrentDownloads
			)));
		}

		if downloader.MaxConcurrentDownloads > 50 {
			return Err(AirError::Configuration(format!(
				"Max concurrent downloads {} exceeds maximum (50)",

				downloader.MaxConcurrentDownloads
			)));
		}

		// Validate DownloadTimeoutSecs range [10, 3600]
		if downloader.DownloadTimeoutSecs < 10 {
			return Err(AirError::Configuration(format!(
				"Download timeout {} seconds is below minimum (10 seconds)",

				downloader.DownloadTimeoutSecs
			)));
		}

		if downloader.DownloadTimeoutSecs > 3600 {
			return Err(AirError::Configuration(format!(
				"Download timeout {} seconds exceeds maximum (3600 seconds = \
				 1 hour)",
				downloader.DownloadTimeoutSecs
			)));
		}

		// Validate MaxRetries range [0, 10]
		if downloader.MaxRetries > 10 {
			return Err(AirError::Configuration(format!(
				"Max retries {} exceeds maximum (10)",

				downloader.MaxRetries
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
