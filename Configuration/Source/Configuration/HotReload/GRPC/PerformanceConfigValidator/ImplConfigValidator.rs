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
use crate::Configuration::HotReload::GRPC::PerformanceConfigValidator::Struct as PerformanceConfigValidator;
use crate::Configuration::HotReload::GRPC::PerformanceConfigValidator::Struct;

impl ConfigValidator for Struct {
	fn validate(&self, config:&Struct) -> Result<()> {
		// Validate range [64, 16384]
		if config.Performance.MemoryLimitMb < 64
			|| config.Performance.MemoryLimitMb > 16384
		{
			return Err(AirError::Configuration(format!(
				"Memory limit {} MB is out of range [64, 16384]",
				config.Performance.MemoryLimitMb
			)));
		}

		// Validate range [10, 100]
		if config.Performance.CPULimitPercent < 10
			|| config.Performance.CPULimitPercent > 100
		{
			return Err(AirError::Configuration(format!(
				"CPU limit {}% is out of range [10, 100]",
				config.Performance.CPULimitPercent
			)));
		}

		// Validate range [100, 102400]
		if config.Performance.DiskLimitMb < 100
			|| config.Performance.DiskLimitMb > 102400
		{
			return Err(AirError::Configuration(format!(
				"Disk limit {} MB is out of range [100, 102400]",
				config.Performance.DiskLimitMb
			)));
		}

		// Validate range [1, 3600]
		if config.Performance.BackgroundTaskIntervalSecs < 1
			|| config.Performance.BackgroundTaskIntervalSecs > 3600
		{
			return Err(AirError::Configuration(format!(
				"Background task interval {} seconds is out of range [1, 3600]",
				config.Performance.BackgroundTaskIntervalSecs
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "PerformanceConfigValidator" }

	fn priority(&self) -> u32 {
		20 // Lowest priority
	}
}
