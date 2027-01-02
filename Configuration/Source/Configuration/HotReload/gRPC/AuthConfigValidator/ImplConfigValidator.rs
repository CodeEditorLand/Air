//! # LibraryAir::Configuration::HotReload::gRPC::AuthConfigValidator::ImplConfigValidator: `ConfigValidator` for `AuthConfigValidator`

impl ConfigValidator for AuthConfigValidator {
	fn validate(&self, config: &ConfigurationAirConfiguration) -> Result<()> {
		if config.Authentication.Enabled {
			if config.Authentication.CredentialsPath.is_empty() {
				return Err(AirError::Configuration(
					"Authentication credentials path cannot be empty when \
					 enabled"
						.to_string(),
				));
			}

			// Validate path security
			if config.Authentication.CredentialsPath.contains("..") {
				return Err(AirError::Configuration(
					"Authentication credentials path contains '..' which is \
					 not allowed"
						.to_string(),
				));
			}
		}

		// Validate range [1, 8760]
		if config.Authentication.TokenExpirationHours < 1
			|| config.Authentication.TokenExpirationHours > 8760
		{
			return Err(AirError::Configuration(format!(
				"Token expiration {} hours is out of range [1, 8760]",
				config.Authentication.TokenExpirationHours
			)));
		}

		// Validate range [1, 1000]
		if config.Authentication.MaxSessions < 1
			|| config.Authentication.MaxSessions > 1000
		{
			return Err(AirError::Configuration(format!(
				"Max sessions {} is out of range [1, 1000]",
				config.Authentication.MaxSessions
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "AuthConfigValidator" }

	fn priority(&self) -> u32 {
		90 // High priority - security configuration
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
			gRPC::AuthConfigValidator::AuthConfigurationValidator as AuthConfigValidator,
		},
	},
	Result,
	dev_log,
};
