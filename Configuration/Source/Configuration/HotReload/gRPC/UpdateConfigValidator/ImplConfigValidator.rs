//! # LibraryAir::Configuration::HotReload::gRPC::UpdateConfigValidator::ImplConfigValidator: `ConfigValidator` for `UpdateConfigValidator`

impl ConfigValidator for UpdateConfigValidator {
	fn validate(&self, config: &ConfigurationAirConfiguration) -> Result<()> {
		if config.Updates.Enabled {
			if config.Updates.UpdateServerURL.is_empty() {
				return Err(AirError::Configuration(
					"Update server URL cannot be empty when updates are \
					 enabled"
						.to_string(),
				));
			}

			// Must be HTTPS
			A!(Guard(
				config.Updates.UpdateServerURL.starts_with("https://"),
				AirError::Configuration(format!(
					"Update server URL must use HTTPS: {}",
					config.Updates.UpdateServerURL
				))
			));

			// Validate URL format
			if !crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::IsValidURL(
				&config.Updates.UpdateServerURL,
			) {
				return Err(AirError::Configuration(format!(
					"Invalid update server URL: {}",

					config.Updates.UpdateServerURL
				)));
			}
		}

		// Validate range [1, 168]
		if config.Updates.CheckIntervalHours < 1
			|| config.Updates.CheckIntervalHours > 168
		{
			return Err(AirError::Configuration(format!(
				"Update check interval {} hours is out of range [1, 168]",
				config.Updates.CheckIntervalHours
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "UpdateConfigValidator" }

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
			gRPC::UpdateConfigValidator::UpdateConfigurationValidator as UpdateConfigValidator,
		},
	},
	Result,
	dev_log,
};
