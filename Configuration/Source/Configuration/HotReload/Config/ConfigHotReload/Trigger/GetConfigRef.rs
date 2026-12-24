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
use crate::AirError;
use crate::Configuration::AirConfiguration::Struct as AirConfig;
use crate::Result;
use crate::dev_log;
use crate::Configuration::HotReload::Config::ConfigHotReload::Struct;

impl Struct {
	/// Borrow the active configuration through a read guard.
	pub async fn GetConfigRef(
		&self,
	) -> tokio::sync::RwLockReadGuard<'_, AirConfig> {
		self.active_config.read().await
	}
}
