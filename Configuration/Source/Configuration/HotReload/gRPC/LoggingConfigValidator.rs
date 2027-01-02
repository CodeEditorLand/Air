//! # LibraryAir::Configuration::HotReload::gRPC::LoggingConfigValidator: validator for the logging section: `Level` in `trace|debug|info|warn|error`, `MaxFileSizeMb` in `[1, 1000]` and `MaxFiles` in `[1, 50]`

pub mod ImplConfigValidator;

/// Validator for the logging section: `Level` in `trace|debug|info|warn|error`,
/// `MaxFileSizeMb` in `[1, 1000]` and `MaxFiles` in `[1, 50]`.
pub struct LoggingConfigurationValidator;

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
