//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Get::GetDebounceDelay: return the debounce delay currently applied by the reload processor

impl ConfigurationHotReload {
	/// Return the debounce delay currently applied by the reload processor.
	pub async fn GetDebounceDelay(&self) -> Duration {
		*self.debounce_delay.read().await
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
