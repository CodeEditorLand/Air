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
use crate::Configuration::AirConfiguration::Struct as AirConfig;
use crate::Result;
use crate::dev_log;
use crate::Configuration::HotReload::Config::ConfigChangeEvent::Struct as ConfigChangeEvent;
use crate::Configuration::HotReload::Config::ConfigChangeRecord::Struct as ConfigChangeRecord;
use crate::Configuration::HotReload::Config::ConfigValidator::Trait as ConfigValidator;
use crate::Configuration::HotReload::Config::ReloadRequest::Enum as ReloadRequest;
use crate::Configuration::HotReload::Config::ReloadStats::Struct as ReloadStats;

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
pub struct Struct {
	/// Current active configuration
	active_config:Arc<RwLock<AirConfig>>,

	/// Previous configuration for rollback
	previous_config:Arc<RwLock<Option<AirConfig>>>,

	/// Last successful configuration hash
	last_config_hash:Arc<RwLock<Option<String>>>,

	/// Configuration file path
	config_path:PathBuf,

	/// Handle of the file-watching task; aborting it drops the OS watcher.
	watch_task:Arc<tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>>,

	/// Change notification sender for subscribers
	change_sender:broadcast::Sender<ConfigChangeEvent>,

	/// Reload request channel (for signal handling and manual triggers)
	reload_tx:mpsc::Sender<ReloadRequest>,

	/// Change history for auditing
	change_history:Arc<RwLock<Vec<ConfigChangeRecord>>>,

	/// Last reload timestamp
	last_reload:Arc<RwLock<Option<DateTime<Utc>>>>,

	/// Last reload duration
	last_reload_duration:Arc<RwLock<Option<Duration>>>,

	/// Whether hot-reload is enabled
	enabled:Arc<AtomicBool>,

	/// Reload debounce delay to prevent rapid successive reloads
	debounce_delay:Duration,

	/// Last file change timestamp (for debouncing)
	last_change_time:Arc<RwLock<Option<Instant>>>,

	/// Reload statistics
	stats:Arc<RwLock<ReloadStats>>,

	/// Validation callbacks
	validators:Arc<RwLock<Vec<Box<dyn ConfigValidator>>>>,

	/// Maximum retry attempts for failed reloads
	max_retries:u32,

	/// Retry delay with exponential backoff
	retry_delay:Duration,

	/// Whether automatic rollback is enabled on validation failure
	auto_rollback_enabled:Arc<AtomicBool>,
}
