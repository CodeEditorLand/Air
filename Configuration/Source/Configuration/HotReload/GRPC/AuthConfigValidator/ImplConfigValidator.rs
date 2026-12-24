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
use crate::AirError;
use crate::Configuration::AirConfiguration::Struct;
use crate::Result;
use crate::dev_log;
use crate::Configuration::HotReload::Config::ConfigValidator::Trait as ConfigValidator;
use crate::Configuration::HotReload::GRPC::AuthConfigValidator::Struct as AuthConfigValidator;
use crate::Configuration::HotReload::GRPC::AuthConfigValidator::Struct;

impl ConfigValidator for Struct {
	fn validate(&self, config:&Struct) -> Result<()> {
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
