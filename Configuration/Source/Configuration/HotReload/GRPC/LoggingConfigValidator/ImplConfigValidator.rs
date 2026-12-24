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
use crate::Configuration::HotReload::GRPC::LoggingConfigValidator::Struct as LoggingConfigValidator;
use crate::Configuration::HotReload::GRPC::LoggingConfigValidator::Struct;

impl ConfigValidator for Struct {
	fn validate(&self, config:&Struct) -> Result<()> {
		let valid_levels = ["trace", "debug", "info", "warn", "error"];

		A!(Guard(
			valid_levels.contains(&config.Logging.Level.as_str()),
			AirError::Configuration(format!(
				"Invalid log level '{}': must be one of: {}",
				config.Logging.Level,
				valid_levels.join(", ")
			))
		));

		// Validate range [1, 1000]
		if config.Logging.MaxFileSizeMb < 1
			|| config.Logging.MaxFileSizeMb > 1000
		{
			return Err(AirError::Configuration(format!(
				"Max log file size {} MB is out of range [1, 1000]",
				config.Logging.MaxFileSizeMb
			)));
		}

		// Validate range [1, 50]
		if config.Logging.MaxFiles < 1 || config.Logging.MaxFiles > 50 {
			return Err(AirError::Configuration(format!(
				"Max log files {} is out of range [1, 50]",
				config.Logging.MaxFiles
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "LoggingConfigValidator" }

	fn priority(&self) -> u32 {
		30 // Lower priority
	}
}
