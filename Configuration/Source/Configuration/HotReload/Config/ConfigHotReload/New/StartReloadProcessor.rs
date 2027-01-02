//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::New::StartReloadProcessor: spawn the task that drains `reload_rx`, debouncing enabled requests by `debounce_delay` and calling `Reload`

impl ConfigurationHotReload {
	/// Spawn the task that drains `reload_rx`: when enabled it debounces
	/// requests by the current `debounce_delay` (500 ms by default, changed
	/// by `SetDebounceDelay`), logs which kind arrived and calls `Reload`.
	pub(crate) fn StartReloadProcessor(
		&self,

		mut reload_rx: mpsc::Receiver<ReloadRequest>,
	) {
		let manager = self.clone();

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				while let Some(request) = reload_rx.recv().await {
					if !manager.enabled.load(Ordering::Acquire) {
						continue;
					}

					// Debounce: wait before processing the request
					let now = manager.Clock.Uptime();

					let debounce_delay = *manager.debounce_delay.read().await;

					{
						let mut last_change =
							manager.last_change_time.write().await;

						match *last_change {
							Some(last) => {
								if now.saturating_sub(last) < debounce_delay {
									continue; // Skip, too soon since last change
								}
							},

							None => {},
						}

						*last_change = Some(now);
					}

					sleep(debounce_delay).await;

					// Process the reload
					match request {
						ReloadRequest::Manual => {
							dev_log!(
								"config",
								"[HotReload] Processing manual reload request"
							);
						},
						ReloadRequest::Signal => {
							dev_log!(
								"config",
								"[HotReload] Processing signal-based reload \
							 request"
							);
						},
						ReloadRequest::FileChange => {
							dev_log!(
								"config",
								"[HotReload] Processing file change reload request"
							);
						},
						ReloadRequest::Periodic => {
							dev_log!(
								"config",
								"processing periodic reload check"
							);
						},
					}

					match manager.Reload().await {
						Ok(()) => {
							dev_log!(
								"config",
								"[HotReload] Request processed and configuration \
							 reloaded"
							);
						},

						Err(e) => {
							dev_log!(
								"config",
								"error: [HotReload] Reload request failed: {}",
								e
							);
						},
					}
				}
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");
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
