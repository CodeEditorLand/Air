//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Trigger::GetConfig: clone the active configuration

impl ConfigurationHotReload {
	/// Clone the active configuration.
	pub async fn GetConfig(&self) -> AirConfig {
		self.active_config.read().await.clone()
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
