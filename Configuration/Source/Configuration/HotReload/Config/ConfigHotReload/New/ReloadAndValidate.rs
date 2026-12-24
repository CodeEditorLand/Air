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
use crate::Configuration::AirConfiguration::Struct;
use crate::Result;
use crate::dev_log;
use crate::Configuration::HotReload::Config::ConfigHotReload::Struct;

impl Struct {
	/// Call `Reload`; kept as a separate name for callers that expect a
	/// reload-and-validate entry point.
	///
	/// # Errors
	///
	/// Propagates `Reload`'s error.
	pub async fn ReloadAndValidate(&self) -> Result<()> { self.Reload().await }
}
