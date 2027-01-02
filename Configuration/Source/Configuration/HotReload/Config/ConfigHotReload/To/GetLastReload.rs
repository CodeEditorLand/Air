//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::To::GetLastReload: return when the last successful reload completed, if any

impl ConfigurationHotReload {
	/// Return when the last successful reload completed, if any.
	pub async fn GetLastReload(&self) -> Option<DateTime<Utc>> {
		*self.last_reload.read().await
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
