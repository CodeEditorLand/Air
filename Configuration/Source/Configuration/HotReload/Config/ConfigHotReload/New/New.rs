//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::New::New: create a hot-reload manager for `config_path` with `initial_config` active, the default validator chain registered, auto-rollback on, `max_retries` 3 and a 1 s retry delay

impl ConfigurationHotReload {
	/// Create a hot-reload manager for `config_path` with `initial_config`
	/// active, the default validator chain registered, auto-rollback on,
	/// `max_retries` 3 and a 1 s retry delay.
	///
	/// Starts the reload request processor and records the initial
	/// configuration hash.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the initial configuration cannot
	/// be hashed.
	pub async fn New(
		config_path: PathBuf,

		initial_config: AirConfig,
	) -> Result<Self> {
		let (change_sender, _) = broadcast::channel(100);

		let (reload_tx, reload_rx) = mpsc::channel(100);

		let manager = Self {
			active_config: Arc::new(RwLock::new(initial_config.clone())),

			auto_rollback_enabled: Arc::new(AtomicBool::new(true)),

			change_history: Arc::new(RwLock::new(Vec::new())),

			change_sender,

			Clock: Hosted::Time::System_Clock::New(),

			config_path,

			debounce_delay: Arc::new(RwLock::new(Duration::from_millis(500))),

			enabled: Arc::new(AtomicBool::new(true)),

			last_change_time: Arc::new(RwLock::new(None)),

			last_config_hash: Arc::new(RwLock::new(None)),

			last_reload: Arc::new(RwLock::new(None)),

			last_reload_duration: Arc::new(RwLock::new(None)),

			max_retries: 3,

			previous_config: Arc::new(RwLock::new(None)),

			reload_tx,

			retry_delay: Duration::from_secs(1),

			stats: Arc::new(RwLock::new(ReloadStats::default())),

			validators: Arc::new(RwLock::new(Self::DefaultValidators())),

			watch_task: Arc::new(tokio::sync::Mutex::new(None)),
		};

		// Initialize last config hash
		let hash =
			crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ComputeHash(
				&initial_config,
			)?;

		*manager.last_config_hash.write().await = Some(hash);

		// Start reload request processor
		manager.StartReloadProcessor(reload_rx);

		Ok(manager)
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
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		HotReload::Config::{
			ConfigHotReload::ConfigurationHotReload,
			ReloadStats::ConfigurationReloadStats as ReloadStats,
		},
	},
	Result,
	dev_log,
};
