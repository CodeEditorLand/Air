//! # LibraryAir::Configuration::HotReload::gRPC::DownloadConfigValidator: validator for the downloader section when `Enabled`: cache directory non-empty and free of `..`, `MaxConcurrentDownloads` in `[1, 50]`, `DownloadTimeoutSecs` in `[10, 3600]` and `MaxRetries` at most 10

pub mod ImplConfigValidator;

/// Validator for the downloader section when `Enabled`: cache directory
/// non-empty and free of `..`, `MaxConcurrentDownloads` in `[1, 50]`,
/// `DownloadTimeoutSecs` in `[10, 3600]` and `MaxRetries` at most 10.
pub struct DownloadConfigurationValidator;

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
