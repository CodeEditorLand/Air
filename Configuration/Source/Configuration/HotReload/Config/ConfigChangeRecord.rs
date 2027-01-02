//! # LibraryAir::Configuration::HotReload::Config::ConfigChangeRecord: configuration change record

/// Configuration change record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationChangeRecord {
	/// When the change happened.
	pub timestamp: DateTime<Utc>,

	/// Field-level changes; empty for a rollback.
	pub changes: Vec<ConfigChange>,

	/// Whether the configuration was validated.
	pub validated: bool,

	/// `Reload` or `Rollback`.
	pub reason: String,

	/// Whether a rollback was performed.
	pub rollback_performed: bool,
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
