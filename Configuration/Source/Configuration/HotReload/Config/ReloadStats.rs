//! # LibraryAir::Configuration::HotReload::Config::ReloadStats: reload statistics for monitoring

/// Reload statistics for monitoring.
#[derive(Debug, Clone, Default)]
pub struct ConfigurationReloadStats {
	/// Every `Reload` call, including retries inside one call.
	pub(crate) total_attempts: u64,

	/// Reloads that succeeded.
	pub(crate) successful_reloads: u64,

	/// Reloads that exhausted their retries.
	pub(crate) failed_reloads: u64,

	/// Validator rejections.
	pub(crate) validation_errors: u64,

	/// Read or parse failures.
	pub(crate) parse_errors: u64,

	/// Rollbacks performed.
	pub(crate) rollback_attempts: u64,

	/// Last error message recorded.
	pub(crate) last_error: Option<String>,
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

use crate::{AirError, Result, dev_log};
