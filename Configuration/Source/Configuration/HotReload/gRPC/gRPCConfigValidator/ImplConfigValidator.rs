//! # LibraryAir::Configuration::HotReload::gRPC::gRPCConfigValidator::ImplConfigValidator: `ConfigValidator` for `gRPCConfigValidator`

impl ConfigValidator for gRPCConfigValidator {
	fn validate(&self, config: &ConfigurationAirConfiguration) -> Result<()> {
		if config.gRPC.BindAddress.is_empty() {
			return Err(AirError::Configuration(
				"gRPC bind address cannot be empty".to_string(),
			));
		}

		// Validate address format
		if !crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::IsValidAddress(
			&config.gRPC.BindAddress,
		) {
			return Err(AirError::Configuration(format!(
				"Invalid gRPC bind address '{}': must be host:port or \
				 [IPv6]:port",
				config.gRPC.BindAddress
			)));
		}

		// Validate range [10, 10000]
		if config.gRPC.MaxConnections < 10 || config.gRPC.MaxConnections > 10000
		{
			return Err(AirError::Configuration(format!(
				"gRPC MaxConnections {} is out of range [10, 10000]",
				config.gRPC.MaxConnections
			)));
		}

		// Validate range [1, 3600]
		if config.gRPC.RequestTimeoutSecs < 1
			|| config.gRPC.RequestTimeoutSecs > 3600
		{
			return Err(AirError::Configuration(format!(
				"gRPC RequestTimeoutSecs {} is out of range [1, 3600]",
				config.gRPC.RequestTimeoutSecs
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "gRPCConfigValidator" }

	fn priority(&self) -> u32 {
		100 // High priority - network configuration is critical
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
			gRPC::gRPCConfigValidator::gRPCConfigurationValidator as gRPCConfigValidator,
		},
	},
	Result,
	dev_log,
};
