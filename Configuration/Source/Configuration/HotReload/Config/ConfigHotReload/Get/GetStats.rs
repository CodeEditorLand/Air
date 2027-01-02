//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Get::GetStats: clone the current reload statistics

impl ConfigurationHotReload {
	/// Clone the current reload statistics.
	pub async fn GetStats(&self) -> ReloadStats {
		self.stats.read().await.clone()
	}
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
	Configuration::HotReload::Config::{
		ConfigHotReload::ConfigurationHotReload,
		ReloadStats::ConfigurationReloadStats as ReloadStats,
	},
	Result,
	dev_log,
};
