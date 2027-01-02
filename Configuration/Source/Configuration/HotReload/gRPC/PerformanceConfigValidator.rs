//! # LibraryAir::Configuration::HotReload::gRPC::PerformanceConfigValidator: validator for the performance section: `MemoryLimitMb` in `[64, 16384]`, `CPULimitPercent` in `[10, 100]`, `DiskLimitMb` in `[100, 102400]` and `BackgroundTaskIntervalSecs` in `[1, 3600]`

pub mod ImplConfigValidator;

/// Validator for the performance section: `MemoryLimitMb` in `[64, 16384]`,
/// `CPULimitPercent` in `[10, 100]`, `DiskLimitMb` in `[100, 102400]` and
/// `BackgroundTaskIntervalSecs` in `[1, 3600]`.
pub struct PerformanceConfigurationValidator;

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

use crate::{AirError, Result, dev_log};
