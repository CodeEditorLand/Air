//! # LibraryAir::Configuration::HotReload::Config::ReloadRequest: reload request from external sources

/// Reload request from external sources.
pub enum ConfigurationReloadRequest {
	/// Manual reload request.
	Manual,

	/// Signal-triggered reload request (for example `SIGHUP`).
	Signal,

	/// File change detected.
	FileChange,

	/// Periodic health check reload.
	Periodic,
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
	Configuration::AirConfiguration::ConfigurationAirConfiguration,
	Result,
	dev_log,
};
