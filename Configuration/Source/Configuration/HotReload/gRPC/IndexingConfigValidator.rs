//! # LibraryAir::Configuration::HotReload::gRPC::IndexingConfigValidator: validator for the indexing section when `Enabled`: index directory non-empty and free of `..`, non-empty `FileTypes`, `MaxFileSizeMb` in `[1, 1024]` and `UpdateIntervalMinutes` in `[1, 1440]`

pub mod ImplConfigValidator;

/// Validator for the indexing section when `Enabled`: index directory
/// non-empty and free of `..`, non-empty `FileTypes`, `MaxFileSizeMb` in
/// `[1, 1024]` and `UpdateIntervalMinutes` in `[1, 1440]`.
pub struct IndexingConfigurationValidator;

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
