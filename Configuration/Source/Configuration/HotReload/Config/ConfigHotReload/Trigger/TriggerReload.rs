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
use crate::Configuration::HotReload::Config::ReloadRequest::Enum as ReloadRequest;
use crate::Configuration::HotReload::Config::ConfigHotReload::Struct;

impl Struct {
	/// Send `ReloadRequest::Manual` to the request channel.
	///
	/// The request processor debounces the request and calls `Reload`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the request channel is closed.
	pub async fn TriggerReload(&self) -> Result<()> {
		self.reload_tx.send(ReloadRequest::Manual).await.map_err(|e| {
			AirError::Configuration(format!("Failed to trigger reload: {}", e))
		})?;

		Ok(())
	}
}
