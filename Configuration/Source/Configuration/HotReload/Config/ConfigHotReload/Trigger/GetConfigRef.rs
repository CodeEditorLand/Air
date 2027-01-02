//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Trigger::GetConfigRef: borrow the active configuration through a read guard

impl ConfigurationHotReload {
	/// Borrow the active configuration through a read guard.
	pub async fn GetConfigRef(
		&self,
	) -> tokio::sync::RwLockReadGuard<'_, AirConfig> {
		self.active_config.read().await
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
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		HotReload::Config::ConfigHotReload::ConfigurationHotReload,
	},
	Result,
	dev_log,
};
