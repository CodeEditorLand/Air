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
	/// Set `enabled` to false and abort the file-watching task, if any.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn DisableFileWatching(&mut self) -> Result<()> {
		self.enabled.store(false, Ordering::Release);

		if let Some(Handle) = self.watch_task.lock().await.take() {
			Handle.abort();
		}

		dev_log!("config", "[HotReload] File watching disabled");

		Ok(())
	}
}
