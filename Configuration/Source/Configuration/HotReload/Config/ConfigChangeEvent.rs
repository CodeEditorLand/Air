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
use crate::Configuration::HotReload::Config::ConfigChange::Struct as ConfigChange;

/// Configuration change event for subscribers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// When the event was produced.
	pub timestamp:DateTime<Utc>,

	/// Hash of the configuration before the change, when known.
	pub old_config_hash:Option<String>,

	/// Hash of the configuration after the change.
	pub new_config_hash:String,

	/// Field-level changes; empty for a rollback.
	pub changes:Vec<ConfigChange>,

	/// Whether the change was applied.
	pub success:bool,
}
