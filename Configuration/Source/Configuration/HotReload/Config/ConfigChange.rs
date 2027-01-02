//! # LibraryAir::Configuration::HotReload::Config::ConfigChange: individual configuration change

/// Individual configuration change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationChange {
	/// Dotted snake_case path of the changed field.
	pub path: String,

	/// Value before the change; `Null` when the field is new.
	pub old_value: serde_json::Value,

	/// Value after the change.
	pub new_value: serde_json::Value,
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
