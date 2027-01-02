//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Get::IsEnabled: whether hot-reload is enabled

impl ConfigurationHotReload {
	/// Whether hot-reload is enabled.
	pub async fn IsEnabled(&self) -> bool {
		self.enabled.load(Ordering::Acquire)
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
	Configuration::HotReload::Config::ConfigHotReload::ConfigurationHotReload,
	Result,
	dev_log,
};
