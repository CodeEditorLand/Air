//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Get::SetDebounceDelay: store `delay` as the debounce delay used by the running reload processor for subsequent requests, and log the new value

impl ConfigurationHotReload {
	/// Store `delay` as the debounce delay used by the running reload
	/// processor for subsequent requests, and log the new value.
	pub async fn SetDebounceDelay(&self, delay: Duration) {
		*self.debounce_delay.write().await = delay;

		dev_log!("config", "[HotReload] Debounce delay set to {:?}", delay);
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
