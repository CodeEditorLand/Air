//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Get::SubscribeChanges: subscribe to configuration change notifications

impl ConfigurationHotReload {
	/// Subscribe to configuration change notifications.
	pub fn SubscribeChanges(&self) -> broadcast::Receiver<ConfigChangeEvent> {
		self.change_sender.subscribe()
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
		ConfigChangeEvent::ConfigurationChangeEvent as ConfigChangeEvent,
		ConfigHotReload::ConfigurationHotReload,
	},
	Result,
	dev_log,
};
