//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Get::SetAutoRollback: set whether a failed reload attempts `Rollback`

impl ConfigurationHotReload {
	/// Set whether a failed reload attempts `Rollback`.
	pub async fn SetAutoRollback(&self, enabled: bool) {
		self.auto_rollback_enabled.store(enabled, Ordering::Release);

		dev_log!(
			"config",
			"[HotReload] Auto-rollback {}",
			if enabled { "enabled" } else { "disabled" }
		);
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
