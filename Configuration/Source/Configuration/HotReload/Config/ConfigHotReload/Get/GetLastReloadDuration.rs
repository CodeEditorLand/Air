//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Get::GetLastReloadDuration: return how long the last successful reload took, if any

impl ConfigurationHotReload {
	/// Return how long the last successful reload took, if any.
	pub async fn GetLastReloadDuration(&self) -> Option<Duration> {
		*self.last_reload_duration.read().await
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
