//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::New::EnableFileWatching: watch the configuration file's parent directory (or the path itself when no existing parent is available) and send `ReloadRequest::FileChange` for every non-access event naming the file

impl ConfigurationHotReload {
	/// Watch the configuration file's parent directory (or the path itself
	/// when no existing parent is available) and send
	/// `ReloadRequest::FileChange` for every non-access event naming the file.
	/// Sets `enabled` to true.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the watcher cannot be created or
	/// the path cannot be watched.
	pub async fn EnableFileWatching(&mut self) -> Result<()> {
		dev_log!(
			"config",
			"[HotReload] Enabling file watching for configuration changes"
		);

		let config_path = self.config_path.clone();

		// Create watcher
		let (tx, mut rx) = tokio::sync::mpsc::channel(100);

		let mut watcher = RecommendedWatcher::new(
			move |res: NotifyResult<Event>| {
				match res {
					Ok(event) => {
						let _ = tx.blocking_send(event);
					},

					Err(_) => {},
				}
			},
			notify::Config::default(),
		)
		.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to create file watcher: {}",
				e
			))
		})?;

		// Watch the configuration file's directory; when the file does not
		// exist yet, watch its existing parent so creation is still detected.
		let watch_path = if config_path.is_file() {
			config_path
				.parent()
				.filter(|Parent| !Parent.as_os_str().is_empty())
				.unwrap_or_else(|| Path::new("."))
				.to_path_buf()
		} else if let Some(Parent) =
			config_path.parent().filter(|Parent| !Parent.as_os_str().is_empty())
		{
			if Parent.exists() {
				Parent.to_path_buf()
			} else {
				config_path.clone()
			}
		} else {
			Path::new(".").to_path_buf()
		};

		watcher.watch(&watch_path, RecursiveMode::NonRecursive).map_err(
			|e| {
				AirError::Configuration(format!(
					"Failed to watch path '{}': {}",
					watch_path.display(),
					e
				))
			},
		)?;

		// Start event processing task. The watcher is moved into the task so it
		// stays alive with the task and `ConfigHotReload` remains `Send`.
		let reload_tx = self.reload_tx.clone();

		let config_path_clone = config_path.clone();

		let Handle = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let _Watcher = watcher;

				while let Some(event) = rx.recv().await {
					dev_log!("config", "file event detected: {:?}", event.kind);

					// Check if the event is for our config file
					let should_reload = event.paths.iter().any(|p| {
						p == &config_path_clone
							|| p == config_path_clone.as_path()
							|| (p.file_name().is_some()
								&& p.file_name()
									== config_path_clone.file_name())
					}) && event.kind
						!= EventKind::Access(notify::event::AccessKind::Any);

					if should_reload {
						let _ = reload_tx.send(ReloadRequest::FileChange).await;
					}
				}
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		{
			let mut Slot = self.watch_task.lock().await;

			if let Some(Previous) = Slot.take() {
				Previous.abort();
			}

			*Slot = Some(Handle);
		}

		self.enabled.store(true, Ordering::Release);

		dev_log!(
			"config",
			"[HotReload] File watching enabled for: {}",
			config_path.display()
		);

		Ok(())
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
		ConfigHotReload::ConfigurationHotReload,
		ReloadRequest::ConfigurationReloadRequest as ReloadRequest,
	},
	Result,
	dev_log,
};
