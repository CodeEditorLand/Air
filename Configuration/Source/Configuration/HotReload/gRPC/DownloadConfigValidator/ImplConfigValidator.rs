//! # LibraryAir::Configuration::HotReload::gRPC::DownloadConfigValidator::ImplConfigValidator: `ConfigValidator` for `DownloadConfigValidator`

impl ConfigValidator for DownloadConfigValidator {
	fn validate(&self, config: &ConfigurationAirConfiguration) -> Result<()> {
		if config.Downloader.Enabled {
			if config.Downloader.CacheDirectory.is_empty() {
				return Err(AirError::Configuration(
					"Download cache directory cannot be empty when enabled"
						.to_string(),
				));
			}

			// Validate path security
			if config.Downloader.CacheDirectory.contains("..") {
				return Err(AirError::Configuration(
					"Download cache directory contains '..' which is not \
					 allowed"
						.to_string(),
				));
			}

			// Validate range [1, 50]
			if config.Downloader.MaxConcurrentDownloads < 1
				|| config.Downloader.MaxConcurrentDownloads > 50
			{
				return Err(AirError::Configuration(format!(
					"Max concurrent downloads {} is out of range [1, 50]",
					config.Downloader.MaxConcurrentDownloads
				)));
			}

			// Validate range [10, 3600]
			if config.Downloader.DownloadTimeoutSecs < 10
				|| config.Downloader.DownloadTimeoutSecs > 3600
			{
				return Err(AirError::Configuration(format!(
					"Download timeout {} seconds is out of range [10, 3600]",
					config.Downloader.DownloadTimeoutSecs
				)));
			}

			// Validate range [0, 10]
			if config.Downloader.MaxRetries > 10 {
				return Err(AirError::Configuration(format!(
					"Max retries {} exceeds maximum (10)",
					config.Downloader.MaxRetries
				)));
			}
		}

		Ok(())
	}

	fn name(&self) -> &str { "DownloadConfigValidator" }

	fn priority(&self) -> u32 {
		50 // Medium priority
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::{
	fs,
	sync::{RwLock, broadcast, mpsc},
	time::sleep,
};
use notify::{
	Event,
	EventKind,
	RecommendedWatcher,
	RecursiveMode,
	Result as NotifyResult,
	Watcher,
};
use chrono::{DateTime, Utc};

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration,
		HotReload::{
			Config::ConfigValidator::ConfigurationValidator as ConfigValidator,
			gRPC::DownloadConfigValidator::DownloadConfigurationValidator as DownloadConfigValidator,
		},
	},
	Result,
	dev_log,
};
