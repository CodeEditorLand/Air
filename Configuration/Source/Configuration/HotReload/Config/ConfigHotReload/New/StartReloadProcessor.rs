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
	/// Spawn the task that drains `reload_rx`: when enabled it debounces
	/// requests by 500 ms, logs which kind arrived and calls `Reload`.
	fn StartReloadProcessor(
		&self,

		mut reload_rx:mpsc::Receiver<ReloadRequest>,
	) {
		let manager = self.clone();

		tokio::spawn(async move {
			while let Some(request) = reload_rx.recv().await {
				if !manager.enabled.load(Ordering::Acquire) {
					continue;
				}

				// Debounce: wait before processing the request
				let now = Instant::now();

				{
					let mut last_change =
						manager.last_change_time.write().await;

					match *last_change {
						Some(last) => {
							if now.duration_since(last) < manager.debounce_delay
							{
								continue; // Skip, too soon since last change
							}
						},

						None => {},
					}

					*last_change = Some(now);
				}

				sleep(manager.debounce_delay).await;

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
						dev_log!("config", "processing periodic reload check");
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
		});
	}
}
