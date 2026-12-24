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
use crate::Configuration::HotReload::GRPC::IndexingConfigValidator::Struct as IndexingConfigValidator;
use crate::Configuration::HotReload::GRPC::IndexingConfigValidator::Struct;

impl ConfigValidator for Struct {
	fn validate(&self, config:&Struct) -> Result<()> {
		if config.Indexing.Enabled {
			if config.Indexing.IndexDirectory.is_empty() {
				return Err(AirError::Configuration(
					"Index directory cannot be empty when indexing is enabled"
						.to_string(),
				));
			}

			// Validate path security
			if config.Indexing.IndexDirectory.contains("..") {
				return Err(AirError::Configuration(
					"Index directory contains '..' which is not allowed"
						.to_string(),
				));
			}

			// Validate file types is not empty
			if config.Indexing.FileTypes.is_empty() {
				return Err(AirError::Configuration(
					"File types to index cannot be empty when indexing is \
					 enabled"
						.to_string(),
				));
			}

			// Validate range [1, 1024]
			if config.Indexing.MaxFileSizeMb < 1
				|| config.Indexing.MaxFileSizeMb > 1024
			{
				return Err(AirError::Configuration(format!(
					"Max file size {} MB is out of range [1, 1024]",
					config.Indexing.MaxFileSizeMb
				)));
			}

			// Validate range [1, 1440]
			if config.Indexing.UpdateIntervalMinutes < 1
				|| config.Indexing.UpdateIntervalMinutes > 1440
			{
				return Err(AirError::Configuration(format!(
					"Index update interval {} minutes is out of range [1, \
					 1440]",
					config.Indexing.UpdateIntervalMinutes
				)));
			}
		}

		Ok(())
	}

	fn name(&self) -> &str { "IndexingConfigValidator" }

	fn priority(&self) -> u32 {
		40 // Lower priority
	}
}
