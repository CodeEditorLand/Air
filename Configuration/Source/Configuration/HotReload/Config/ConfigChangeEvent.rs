//! # LibraryAir::Configuration::HotReload::Config::ConfigChangeEvent: configuration change event for subscribers

/// Configuration change event for subscribers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationChangeEvent {
	/// When the event was produced.
	pub timestamp: DateTime<Utc>,

	/// Hash of the configuration before the change, when known.
	pub old_config_hash: Option<String>,

	/// Hash of the configuration after the change.
	pub new_config_hash: String,

	/// Field-level changes; empty for a rollback.
	pub changes: Vec<ConfigChange>,

	/// Whether the change was applied.
	pub success: bool,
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
	Configuration::HotReload::Config::ConfigChange::ConfigurationChange as ConfigChange,
	Result,
	dev_log,
};
