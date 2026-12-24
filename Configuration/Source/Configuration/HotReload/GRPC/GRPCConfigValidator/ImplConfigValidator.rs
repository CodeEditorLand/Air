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
use crate::Configuration::HotReload::GRPC::GRPCConfigValidator::Struct as gRPCConfigValidator;
use crate::Configuration::HotReload::GRPC::GRPCConfigValidator::Struct;

impl ConfigValidator for Struct {
	fn validate(&self, config:&Struct) -> Result<()> {
		if config.gRPC.BindAddress.is_empty() {
			return Err(AirError::Configuration(
				"gRPC bind address cannot be empty".to_string(),
			));
		}

		// Validate address format
		if !crate::Configuration::ConfigurationManager::Struct::IsValidAddress(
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
