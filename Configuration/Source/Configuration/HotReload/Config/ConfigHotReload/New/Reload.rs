//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::New::Reload: reload the configuration from `config_path`, retrying up to `max_retries` times with exponential backoff, then rolling back when auto-rollback is on

impl ConfigurationHotReload {
	/// Reload the configuration from `config_path`, retrying up to
	/// `max_retries` times with exponential backoff, then rolling back when
	/// auto-rollback is on. On success updates `last_reload`,
	/// `last_reload_duration` and the statistics.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when hot-reload is disabled or every
	/// attempt fails; the last attempt's error is returned after the rollback
	/// attempt.
	pub async fn Reload(&self) -> Result<()> {
		dev_log!(
			"config",
			"[HotReload] Reloading configuration from: {}",
			self.config_path.display()
		);

		// Check if enabled
		A!(Guard(
			self.enabled.load(Ordering::Acquire),
			AirError::Configuration("Hot-reload is disabled".to_string())
		));

		let Clock = Hosted::Time::System_Clock::New();

		let start_time = Clock.Uptime();

		// Update statistics
		{
			let mut stats = self.stats.write().await;

			stats.total_attempts += 1;
		}

		// Retry logic
		let mut last_error = None;

		for attempt in 0..=self.max_retries {
			match self.AttemptReload().await {
				Ok(()) => {
					let duration = Clock.Uptime().saturating_sub(start_time);

					*self.last_reload_duration.write().await = Some(duration);

					// Update success statistics
					{
						let mut stats = self.stats.write().await;

						stats.successful_reloads += 1;

						stats.last_error = None;
					}

					dev_log!(
						"config",
						"[HotReload] Configuration reloaded successfully in \
						 {:?}",
						duration
					);

					return Ok(());
				},

				Err(e) => {
					last_error = Some(e.clone());

					if attempt < self.max_retries {
						// Shared bounded doubling: saturates instead of
						// overflowing for a large attempt.
						let delay = Hosted::Backoff::Exponential::Fn(
							attempt,
							self.retry_delay,
							Duration::MAX,
						);

						dev_log!(
							"config",
							"warn: [HotReload] Reload attempt {} failed, \
							 retrying in {:?}: {}",
							attempt + 1,
							delay,
							e
						);

						sleep(delay).await;
					}
				},
			}
		}

		// All attempts failed
		{
			let mut stats = self.stats.write().await;

			stats.failed_reloads += 1;

			stats.last_error = last_error.as_ref().map(|e| e.to_string());
		}

		// Attempt rollback if enabled
		if self.auto_rollback_enabled.load(Ordering::Acquire) {
			dev_log!(
				"config",
				"[HotReload] Attempting rollback due to reload failure"
			);

			match self.Rollback().await {
				Err(rollback_err) => {
					dev_log!(
						"config",
						"error: [HotReload] Rollback also failed: {}",
						rollback_err
					);
				},

				Ok(_) => {},
			}
		}

		Err(last_error.unwrap_or_else(|| {
			AirError::Configuration("Unknown error".to_string())
		}))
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
	Configuration::HotReload::Config::ConfigHotReload::ConfigurationHotReload,
	Result,
	dev_log,
};
