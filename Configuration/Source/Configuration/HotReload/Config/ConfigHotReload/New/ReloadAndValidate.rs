//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::New::ReloadAndValidate: call `Reload`; kept as a separate name for callers that expect a reload-and-validate entry point

impl ConfigurationHotReload {
	/// Call `Reload`; kept as a separate name for callers that expect a
	/// reload-and-validate entry point.
	///
	/// # Errors
	///
	/// Propagates `Reload`'s error.
	pub async fn ReloadAndValidate(&self) -> Result<()> { self.Reload().await }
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
