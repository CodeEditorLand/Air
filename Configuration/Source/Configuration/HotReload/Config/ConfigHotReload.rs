//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload: configuration hot-reload manager with file watching and validation

pub mod New;

pub mod Trigger;

pub mod To;

pub mod Get;

/// Configuration hot-reload manager with file watching and validation.
///
/// Clones share the active/previous configuration, history, statistics,
/// validators and watcher task handle through `Arc`; the spawned reload
/// processor holds a clone so it can call `Reload`.
#[derive(Clone)]
pub struct ConfigurationHotReload {
	/// Current active configuration
	active_config: Arc<RwLock<AirConfig>>,

	/// Previous configuration for rollback
	previous_config: Arc<RwLock<Option<AirConfig>>>,

	/// Last successful configuration hash
	last_config_hash: Arc<RwLock<Option<String>>>,

	/// Configuration file path
	config_path: PathBuf,

	/// Handle of the file-watching task; aborting it drops the OS watcher.
	watch_task: Arc<tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>>,

	/// Change notification sender for subscribers
	change_sender: broadcast::Sender<ConfigChangeEvent>,

	/// Reload request channel (for signal handling and manual triggers)
	reload_tx: mpsc::Sender<ReloadRequest>,

	/// Change history for auditing
	change_history: Arc<RwLock<Vec<ConfigChangeRecord>>>,

	/// Last reload timestamp
	last_reload: Arc<RwLock<Option<DateTime<Utc>>>>,

	/// Last reload duration
	last_reload_duration: Arc<RwLock<Option<Duration>>>,

	/// Whether hot-reload is enabled
	enabled: Arc<AtomicBool>,

	/// Reload debounce delay to prevent rapid successive reloads; shared so
	/// `SetDebounceDelay` changes the delay used by the running processor.
	debounce_delay: Arc<RwLock<Duration>>,

	/// Last file change timestamp (for debouncing)
	last_change_time: Arc<RwLock<Option<Duration>>>,

	/// Monotonic clock for the reload debounce.
	Clock: Hosted::Time::System_Clock,

	/// Reload statistics
	stats: Arc<RwLock<ReloadStats>>,

	/// Validation callbacks
	validators: Arc<RwLock<Vec<Box<dyn ConfigValidator>>>>,

	/// Maximum retry attempts for failed reloads
	max_retries: u32,

	/// Retry delay with exponential backoff
	retry_delay: Duration,

	/// Whether automatic rollback is enabled on validation failure
	auto_rollback_enabled: Arc<AtomicBool>,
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
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		HotReload::Config::{
			ConfigChangeEvent::ConfigurationChangeEvent as ConfigChangeEvent,
			ConfigChangeRecord::ConfigurationChangeRecord as ConfigChangeRecord,
			ConfigValidator::ConfigurationValidator as ConfigValidator,
			ReloadRequest::ConfigurationReloadRequest as ReloadRequest,
			ReloadStats::ConfigurationReloadStats as ReloadStats,
		},
	},
	Result,
	dev_log,
};
