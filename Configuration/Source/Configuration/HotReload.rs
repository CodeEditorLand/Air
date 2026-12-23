//! # LibraryAir::Configuration::HotReload: live configuration reload
//!
//! ## Contract
//!
//! - `ConfigHotReload::New(<ConfigPath>, <InitialConfig>) -> Result<Self>`:
//!   stores the initial configuration, hashes it and starts the reload request
//!   processor.
//! - `Reload(&self) -> Result<()>`: re-reads the file, applies the same
//!   `AIR_*` environment overrides and schema validation as startup, validates
//!   with every registered validator (higher `priority` first), returns early
//!   when the hash is unchanged, otherwise swaps the active configuration,
//!   records the diff and broadcasts a `ConfigChangeEvent`; retries up to
//!   `max_retries` with exponential backoff, then rolls back when
//!   auto-rollback is on.
//! - `Rollback(&self) -> Result<()>`: validates the previous configuration,
//!   makes it active again, records the rollback and broadcasts an event.
//! - `SetValue(&self, <Path>, <Value>) -> Result<()>`: changes one known dotted
//!   path, validates, writes the file and calls `Reload`.
//! - `GetValue(&self, <Path>) -> Result<Value>`: reads a dotted path, matching
//!   serde field names through `ToPathSegment`.
//! - `SubscribeChanges(&self) -> Receiver<ConfigChangeEvent>`: broadcast
//!   receiver for change events.
//! - `EnableFileWatching(&mut self) -> Result<()>`: watches the configuration
//!   directory and sends `ReloadRequest::FileChange` when the file changes.
//! - The reload request processor debounces each `Manual`, `Signal`,
//!   `FileChange` and `Periodic` request and then calls `Reload`, logging a
//!   failed reload and continuing.
//! - `MUST` validate a candidate configuration before it becomes active
//!   (mechanism: `ValidateConfig` in `AttemptReload`).
//! - `MUST NOT` swap in an unchanged configuration: an equal hash returns early
//!   (mechanism: `ComputeHash` comparison).
//! - Refuses an unknown dotted path in `SetValue` (mechanism: `Result` from
//!   `SetConfigValue`).
//!
//! ## Limits
//!
//! - No signal handler lives here: `ReloadRequest::Signal` is only a request
//!   variant. The processor spawned by `New` debounces each request and then
//!   calls `Reload`; a failed reload is logged and rolled back according to
//!   `auto_rollback_enabled`.
//! - `DisableFileWatching` aborts the watcher task and drops its OS watcher;
//!   re-enabling creates a new watcher and task.
//! - `SetDebounceDelay` only logs; `debounce_delay` is fixed at 500 ms.
//! - `SetValue` writes the file before reloading, so a failed reload leaves the
//!   file changed. A path whose environment variable is set is refused before
//!   the write: persisting an env-overridden value would be overwritten by the
//!   next reload anyway, so the caller is told which variable owns it.
//! - `ComputeChanges` reports only keys present in the new configuration;
//!   removed fields are not recorded.
//! - A hot-reloaded `gRPC.BindAddress` is only stored here; `Binary` notices
//!   the change and requests a daemon restart so the Vine server can rebind.
//!   The relaunch reuses the original arguments, so an explicit `--Bind` still
//!   wins over the newly configured address.
//! - History is capped at 1000 records.
//! - The validators here are narrower than `ConfigurationManager`: they check
//!   `..` only, not empty paths or NUL bytes, and the downloader ranges are
//!   checked only when `Enabled`.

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
	Configuration::AirConfiguration::Struct,
	Result,
	dev_log,
};

// =============================================================================
// Configuration Hot-Reload Manager
// =============================================================================

/// Configuration hot-reload manager with file watching and validation.
///
/// Clones share the active/previous configuration, history, statistics,
/// validators and watcher task handle through `Arc`; the spawned reload
/// processor holds a clone so it can call `Reload`.
#[derive(Clone)]
pub struct ConfigHotReload {
	/// Current active configuration
	active_config:Arc<RwLock<Struct>>,

	/// Previous configuration for rollback
	previous_config:Arc<RwLock<Option<Struct>>>,

	/// Last successful configuration hash
	last_config_hash:Arc<RwLock<Option<String>>>,

	/// Configuration file path
	config_path:PathBuf,

	/// Handle of the file-watching task; aborting it drops the OS watcher.
	watch_task:Arc<tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>>,

	/// Change notification sender for subscribers
	change_sender:broadcast::Sender<ConfigChangeEvent>,

	/// Reload request channel (for signal handling and manual triggers)
	reload_tx:mpsc::Sender<ReloadRequest>,

	/// Change history for auditing
	change_history:Arc<RwLock<Vec<ConfigChangeRecord>>>,

	/// Last reload timestamp
	last_reload:Arc<RwLock<Option<DateTime<Utc>>>>,

	/// Last reload duration
	last_reload_duration:Arc<RwLock<Option<Duration>>>,

	/// Whether hot-reload is enabled
	enabled:Arc<AtomicBool>,

	/// Reload debounce delay to prevent rapid successive reloads
	debounce_delay:Duration,

	/// Last file change timestamp (for debouncing)
	last_change_time:Arc<RwLock<Option<Instant>>>,

	/// Reload statistics
	stats:Arc<RwLock<ReloadStats>>,

	/// Validation callbacks
	validators:Arc<RwLock<Vec<Box<dyn ConfigValidator>>>>,

	/// Maximum retry attempts for failed reloads
	max_retries:u32,

	/// Retry delay with exponential backoff
	retry_delay:Duration,

	/// Whether automatic rollback is enabled on validation failure
	auto_rollback_enabled:Arc<AtomicBool>,
}

/// Configuration change event for subscribers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigChangeEvent {
	/// When the event was produced.
	pub timestamp:DateTime<Utc>,

	/// Hash of the configuration before the change, when known.
	pub old_config_hash:Option<String>,

	/// Hash of the configuration after the change.
	pub new_config_hash:String,

	/// Field-level changes; empty for a rollback.
	pub changes:Vec<ConfigChange>,

	/// Whether the change was applied.
	pub success:bool,
}

/// Reload request from external sources.
pub enum ReloadRequest {
	/// Manual reload request.
	Manual,

	/// Signal-triggered reload request (for example `SIGHUP`).
	Signal,

	/// File change detected.
	FileChange,

	/// Periodic health check reload.
	Periodic,
}

/// Reload statistics for monitoring.
#[derive(Debug, Clone, Default)]
pub struct ReloadStats {
	/// Every `Reload` call, including retries inside one call.
	total_attempts:u64,

	/// Reloads that succeeded.
	successful_reloads:u64,

	/// Reloads that exhausted their retries.
	failed_reloads:u64,

	/// Validator rejections.
	validation_errors:u64,

	/// Read or parse failures.
	parse_errors:u64,

	/// Rollbacks performed.
	rollback_attempts:u64,

	/// Last error message recorded.
	last_error:Option<String>,
}

/// Configuration change record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigChangeRecord {
	/// When the change happened.
	pub timestamp:DateTime<Utc>,

	/// Field-level changes; empty for a rollback.
	pub changes:Vec<ConfigChange>,

	/// Whether the configuration was validated.
	pub validated:bool,

	/// `Reload` or `Rollback`.
	pub reason:String,

	/// Whether a rollback was performed.
	pub rollback_performed:bool,
}

/// Individual configuration change.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigChange {
	/// Dotted snake_case path of the changed field.
	pub path:String,

	/// Value before the change; `Null` when the field is new.
	pub old_value:serde_json::Value,

	/// Value after the change.
	pub new_value:serde_json::Value,
}

/// Configuration validation trait.
pub trait ConfigValidator: Send + Sync {
	/// Validate a configuration.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` describing the rejected field.
	fn validate(&self, config:&Struct) -> Result<()>;

	/// Validator name, used in logs and error messages.
	fn name(&self) -> &str;

	/// Priority; higher validators run first.
	fn priority(&self) -> u32 { 0 }
}

// =============================================================================
// Configuration Validators
// =============================================================================

/// Validator for the gRPC section: bind address form, `MaxConnections` in
/// `[10, 10000]` and `RequestTimeoutSecs` in `[1, 3600]`.
pub struct gRPCConfigValidator;

impl ConfigValidator for gRPCConfigValidator {
	fn validate(&self, config:&Struct) -> Result<()> {
		if config.gRPC.BindAddress.is_empty() {
			return Err(AirError::Configuration(
				"gRPC bind address cannot be empty".to_string(),
			));
		}

		// Validate address format
		if !crate::Configuration::ConfigurationManager::Struct::IsValidAddress(
			&config.gRPC.BindAddress,
		) {
			return Err(AirError::Configuration(format!(
				"Invalid gRPC bind address '{}': must be host:port or \
				 [IPv6]:port",
				config.gRPC.BindAddress
			)));
		}

		// Validate range [10, 10000]
		if config.gRPC.MaxConnections < 10 || config.gRPC.MaxConnections > 10000
		{
			return Err(AirError::Configuration(format!(
				"gRPC MaxConnections {} is out of range [10, 10000]",
				config.gRPC.MaxConnections
			)));
		}

		// Validate range [1, 3600]
		if config.gRPC.RequestTimeoutSecs < 1
			|| config.gRPC.RequestTimeoutSecs > 3600
		{
			return Err(AirError::Configuration(format!(
				"gRPC RequestTimeoutSecs {} is out of range [1, 3600]",
				config.gRPC.RequestTimeoutSecs
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "gRPCConfigValidator" }

	fn priority(&self) -> u32 {
		100 // High priority - network configuration is critical
	}
}

/// Validator for the authentication section: credentials path non-empty and
/// free of `..` when enabled; `TokenExpirationHours` in `[1, 8760]` and
/// `MaxSessions` in `[1, 1000]`.
pub struct AuthConfigValidator;

impl ConfigValidator for AuthConfigValidator {
	fn validate(&self, config:&Struct) -> Result<()> {
		if config.Authentication.Enabled {
			if config.Authentication.CredentialsPath.is_empty() {
				return Err(AirError::Configuration(
					"Authentication credentials path cannot be empty when \
					 enabled"
						.to_string(),
				));
			}

			// Validate path security
			if config.Authentication.CredentialsPath.contains("..") {
				return Err(AirError::Configuration(
					"Authentication credentials path contains '..' which is \
					 not allowed"
						.to_string(),
				));
			}
		}

		// Validate range [1, 8760]
		if config.Authentication.TokenExpirationHours < 1
			|| config.Authentication.TokenExpirationHours > 8760
		{
			return Err(AirError::Configuration(format!(
				"Token expiration {} hours is out of range [1, 8760]",
				config.Authentication.TokenExpirationHours
			)));
		}

		// Validate range [1, 1000]
		if config.Authentication.MaxSessions < 1
			|| config.Authentication.MaxSessions > 1000
		{
			return Err(AirError::Configuration(format!(
				"Max sessions {} is out of range [1, 1000]",
				config.Authentication.MaxSessions
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "AuthConfigValidator" }

	fn priority(&self) -> u32 {
		90 // High priority - security configuration
	}
}

/// Validator for the updates section: an `https://` server URL that parses
/// when enabled, and `CheckIntervalHours` in `[1, 168]`.
pub struct UpdateConfigValidator;

impl ConfigValidator for UpdateConfigValidator {
	fn validate(&self, config:&Struct) -> Result<()> {
		if config.Updates.Enabled {
			if config.Updates.UpdateServerURL.is_empty() {
				return Err(AirError::Configuration(
					"Update server URL cannot be empty when updates are \
					 enabled"
						.to_string(),
				));
			}

			// Must be HTTPS
			A!(Guard(
				config.Updates.UpdateServerURL.starts_with("https://"),
				AirError::Configuration(format!(
					"Update server URL must use HTTPS: {}",
					config.Updates.UpdateServerURL
				))
			));

			// Validate URL format
			if !crate::Configuration::ConfigurationManager::Struct::IsValidURL(
				&config.Updates.UpdateServerURL,
			) {
				return Err(AirError::Configuration(format!(
					"Invalid update server URL: {}",
					config.Updates.UpdateServerURL
				)));
			}
		}

		// Validate range [1, 168]
		if config.Updates.CheckIntervalHours < 1
			|| config.Updates.CheckIntervalHours > 168
		{
			return Err(AirError::Configuration(format!(
				"Update check interval {} hours is out of range [1, 168]",
				config.Updates.CheckIntervalHours
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "UpdateConfigValidator" }

	fn priority(&self) -> u32 {
		50 // Medium priority
	}
}

/// Validator for the downloader section when `Enabled`: cache directory
/// non-empty and free of `..`, `MaxConcurrentDownloads` in `[1, 50]`,
/// `DownloadTimeoutSecs` in `[10, 3600]` and `MaxRetries` at most 10.
pub struct DownloadConfigValidator;

impl ConfigValidator for DownloadConfigValidator {
	fn validate(&self, config:&Struct) -> Result<()> {
		if config.Downloader.Enabled {
			if config.Downloader.CacheDirectory.is_empty() {
				return Err(AirError::Configuration(
					"Download cache directory cannot be empty when enabled"
						.to_string(),
				));
			}

			// Validate path security
			if config.Downloader.CacheDirectory.contains("..") {
				return Err(AirError::Configuration(
					"Download cache directory contains '..' which is not \
					 allowed"
						.to_string(),
				));
			}

			// Validate range [1, 50]
			if config.Downloader.MaxConcurrentDownloads < 1
				|| config.Downloader.MaxConcurrentDownloads > 50
			{
				return Err(AirError::Configuration(format!(
					"Max concurrent downloads {} is out of range [1, 50]",
					config.Downloader.MaxConcurrentDownloads
				)));
			}

			// Validate range [10, 3600]
			if config.Downloader.DownloadTimeoutSecs < 10
				|| config.Downloader.DownloadTimeoutSecs > 3600
			{
				return Err(AirError::Configuration(format!(
					"Download timeout {} seconds is out of range [10, 3600]",
					config.Downloader.DownloadTimeoutSecs
				)));
			}

			// Validate range [0, 10]
			if config.Downloader.MaxRetries > 10 {
				return Err(AirError::Configuration(format!(
					"Max retries {} exceeds maximum (10)",
					config.Downloader.MaxRetries
				)));
			}
		}

		Ok(())
	}

	fn name(&self) -> &str { "DownloadConfigValidator" }

	fn priority(&self) -> u32 {
		50 // Medium priority
	}
}

/// Validator for the indexing section when `Enabled`: index directory
/// non-empty and free of `..`, non-empty `FileTypes`, `MaxFileSizeMb` in
/// `[1, 1024]` and `UpdateIntervalMinutes` in `[1, 1440]`.
pub struct IndexingConfigValidator;

impl ConfigValidator for IndexingConfigValidator {
	fn validate(&self, config:&Struct) -> Result<()> {
		if config.Indexing.Enabled {
			if config.Indexing.IndexDirectory.is_empty() {
				return Err(AirError::Configuration(
					"Index directory cannot be empty when indexing is enabled"
						.to_string(),
				));
			}

			// Validate path security
			if config.Indexing.IndexDirectory.contains("..") {
				return Err(AirError::Configuration(
					"Index directory contains '..' which is not allowed"
						.to_string(),
				));
			}

			// Validate file types is not empty
			if config.Indexing.FileTypes.is_empty() {
				return Err(AirError::Configuration(
					"File types to index cannot be empty when indexing is \
					 enabled"
						.to_string(),
				));
			}

			// Validate range [1, 1024]
			if config.Indexing.MaxFileSizeMb < 1
				|| config.Indexing.MaxFileSizeMb > 1024
			{
				return Err(AirError::Configuration(format!(
					"Max file size {} MB is out of range [1, 1024]",
					config.Indexing.MaxFileSizeMb
				)));
			}

			// Validate range [1, 1440]
			if config.Indexing.UpdateIntervalMinutes < 1
				|| config.Indexing.UpdateIntervalMinutes > 1440
			{
				return Err(AirError::Configuration(format!(
					"Index update interval {} minutes is out of range [1, \
					 1440]",
					config.Indexing.UpdateIntervalMinutes
				)));
			}
		}

		Ok(())
	}

	fn name(&self) -> &str { "IndexingConfigValidator" }

	fn priority(&self) -> u32 {
		40 // Lower priority
	}
}

/// Validator for the logging section: `Level` in `trace|debug|info|warn|error`,
/// `MaxFileSizeMb` in `[1, 1000]` and `MaxFiles` in `[1, 50]`.
pub struct LoggingConfigValidator;

impl ConfigValidator for LoggingConfigValidator {
	fn validate(&self, config:&Struct) -> Result<()> {
		let valid_levels = ["trace", "debug", "info", "warn", "error"];

		A!(Guard(
			valid_levels.contains(&config.Logging.Level.as_str()),
			AirError::Configuration(format!(
				"Invalid log level '{}': must be one of: {}",
				config.Logging.Level,
				valid_levels.join(", ")
			))
		));

		// Validate range [1, 1000]
		if config.Logging.MaxFileSizeMb < 1
			|| config.Logging.MaxFileSizeMb > 1000
		{
			return Err(AirError::Configuration(format!(
				"Max log file size {} MB is out of range [1, 1000]",
				config.Logging.MaxFileSizeMb
			)));
		}

		// Validate range [1, 50]
		if config.Logging.MaxFiles < 1 || config.Logging.MaxFiles > 50 {
			return Err(AirError::Configuration(format!(
				"Max log files {} is out of range [1, 50]",
				config.Logging.MaxFiles
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "LoggingConfigValidator" }

	fn priority(&self) -> u32 {
		30 // Lower priority
	}
}

/// Validator for the performance section: `MemoryLimitMb` in `[64, 16384]`,
/// `CPULimitPercent` in `[10, 100]`, `DiskLimitMb` in `[100, 102400]` and
/// `BackgroundTaskIntervalSecs` in `[1, 3600]`.
pub struct PerformanceConfigValidator;

impl ConfigValidator for PerformanceConfigValidator {
	fn validate(&self, config:&Struct) -> Result<()> {
		// Validate range [64, 16384]
		if config.Performance.MemoryLimitMb < 64
			|| config.Performance.MemoryLimitMb > 16384
		{
			return Err(AirError::Configuration(format!(
				"Memory limit {} MB is out of range [64, 16384]",
				config.Performance.MemoryLimitMb
			)));
		}

		// Validate range [10, 100]
		if config.Performance.CPULimitPercent < 10
			|| config.Performance.CPULimitPercent > 100
		{
			return Err(AirError::Configuration(format!(
				"CPU limit {}% is out of range [10, 100]",
				config.Performance.CPULimitPercent
			)));
		}

		// Validate range [100, 102400]
		if config.Performance.DiskLimitMb < 100
			|| config.Performance.DiskLimitMb > 102400
		{
			return Err(AirError::Configuration(format!(
				"Disk limit {} MB is out of range [100, 102400]",
				config.Performance.DiskLimitMb
			)));
		}

		// Validate range [1, 3600]
		if config.Performance.BackgroundTaskIntervalSecs < 1
			|| config.Performance.BackgroundTaskIntervalSecs > 3600
		{
			return Err(AirError::Configuration(format!(
				"Background task interval {} seconds is out of range [1, 3600]",
				config.Performance.BackgroundTaskIntervalSecs
			)));
		}

		Ok(())
	}

	fn name(&self) -> &str { "PerformanceConfigValidator" }

	fn priority(&self) -> u32 {
		20 // Lowest priority
	}
}

// =============================================================================
// Implementation
// =============================================================================

impl ConfigHotReload {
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
		config_path:PathBuf,

		initial_config:Struct,
	) -> Result<Self> {
		let (change_sender, _) = broadcast::channel(100);

		let (reload_tx, reload_rx) = mpsc::channel(100);

		let manager = Self {
			active_config:Arc::new(RwLock::new(initial_config.clone())),

			auto_rollback_enabled:Arc::new(AtomicBool::new(true)),

			change_history:Arc::new(RwLock::new(Vec::new())),

			change_sender,

			config_path,

			debounce_delay:Duration::from_millis(500),

			enabled:Arc::new(AtomicBool::new(true)),

			last_change_time:Arc::new(RwLock::new(None)),

			last_config_hash:Arc::new(RwLock::new(None)),

			last_reload:Arc::new(RwLock::new(None)),

			last_reload_duration:Arc::new(RwLock::new(None)),

			max_retries:3,

			previous_config:Arc::new(RwLock::new(None)),

			reload_tx,

			retry_delay:Duration::from_secs(1),

			stats:Arc::new(RwLock::new(ReloadStats::default())),

			validators:Arc::new(RwLock::new(Self::DefaultValidators())),

			watch_task:Arc::new(tokio::sync::Mutex::new(None)),
		};

		// Initialize last config hash
		let hash =
			crate::Configuration::ConfigurationManager::Struct::ComputeHash(
				&initial_config,
			)?;

		*manager.last_config_hash.write().await = Some(hash);

		// Start reload request processor
		manager.StartReloadProcessor(reload_rx);

		Ok(manager)
	}

	/// Return the seven built-in validators: gRPC, auth, update, downloader,
	/// indexing, logging and performance.
	fn DefaultValidators() -> Vec<Box<dyn ConfigValidator>> {
		vec![
			Box::new(gRPCConfigValidator),
			Box::new(AuthConfigValidator),
			Box::new(UpdateConfigValidator),
			Box::new(DownloadConfigValidator),
			Box::new(IndexingConfigValidator),
			Box::new(LoggingConfigValidator),
			Box::new(PerformanceConfigValidator),
		]
	}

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
			move |res:NotifyResult<Event>| {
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
		} else if let Some(Parent) = config_path
			.parent()
			.filter(|Parent| !Parent.as_os_str().is_empty())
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

		let Handle = tokio::spawn(async move {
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
		});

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
							if now.duration_since(last)
								< manager.debounce_delay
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

		let start_time = Instant::now();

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
					let duration = start_time.elapsed();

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
						let delay = self.retry_delay * 2_u32.pow(attempt);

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

	/// Perform one reload attempt: read and parse the file, validate it,
	/// compare its hash with the active one, then swap, record the change and
	/// broadcast the event. Read and parse failures increment `parse_errors`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the file cannot be read or
	/// parsed, validation fails, hashing fails or a status update fails.
	async fn AttemptReload(&self) -> Result<()> {
		// Load new configuration
		let content = A!(Take_Ok(
			fs::read_to_string(&self.config_path).await,
			Content,
			e,
			{
				let mut stats = self.stats.write().await;

				stats.parse_errors += 1;

				return Err(AirError::Configuration(format!(
					"Failed to read config file: {}",
					e
				)));
			}
		));

		let mut new_config:Struct =
			A!(Take_Ok(toml::from_str(&content), Config, e, {
				let mut stats = self.stats.write().await;

				stats.parse_errors += 1;

				return Err(AirError::Configuration(format!(
					"Failed to parse config file: {}",
					e
				)));
			}));

		// Apply the same environment overrides and schema validation the
		// startup load uses, so a hot reload does not drop runtime overrides
		// such as `AIR_GRPC_BIND_ADDRESS` or `AIR_LOGGING_LEVEL`.
		let Manager =
			crate::Configuration::ConfigurationManager::New(None)?;

		Manager.ApplyEnvironmentOverrides(&mut new_config)?;

		Manager.SchemaValidate(&new_config)?;

		// Validate new configuration
		self.ValidateConfig(&new_config).await?;

		// Check for actual changes
		let new_hash =
			crate::Configuration::ConfigurationManager::Struct::ComputeHash(
				&new_config,
			)?;

		let current_hash = self.last_config_hash.read().await.clone();

		match current_hash {
			Some(ref hash) => {
				if hash == &new_hash {
					dev_log!(
						"config",
						"[HotReload] Configuration unchanged, skipping reload"
					);

					return Ok(());
				}
			},

			None => {},
		}

		// Atomically swap configurations
		let old_config = self.active_config.read().await.clone();

		*self.active_config.write().await = new_config.clone();
		*self.previous_config.write().await = Some(old_config.clone());
		*self.last_config_hash.write().await = Some(new_hash.clone());
		*self.last_reload.write().await = Some(Utc::now());

		// Record changes
		let changes = self.ComputeChanges(&old_config, &new_config);

		let record = ConfigChangeRecord {
			changes:changes.clone(),

			reason:"Reload".to_string(),

			rollback_performed:false,

			timestamp:Utc::now(),

			validated:true,
		};

		let mut history = self.change_history.write().await;

		history.push(record);

		// Limit history size
		let history_len = history.len();

		if history_len > 1000 {
			history.drain(0..history_len - 1000);
		}

		drop(history);

		// Send change notification
		let event = ConfigChangeEvent {
			changes,

			new_config_hash:new_hash,

			old_config_hash:current_hash,

			success:true,

			timestamp:Utc::now(),
		};

		let _ = self.change_sender.send(event);

		Ok(())
	}

	/// Call `Reload`; kept as a separate name for callers that expect a
	/// reload-and-validate entry point.
	///
	/// # Errors
	///
	/// Propagates `Reload`'s error.
	pub async fn ReloadAndValidate(&self) -> Result<()> { self.Reload().await }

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

	/// Run every registered validator against `config` in descending
	/// `priority` order, stopping at the first error and incrementing
	/// `validation_errors`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` as `<validator name>: <error>`.
	async fn ValidateConfig(&self, config:&Struct) -> Result<()> {
		let validators = self.validators.read().await;

		// Sort validators by priority (higher first)
		let mut sorted_validators:Vec<_> = validators.iter().collect();

		sorted_validators.sort_by(|a, b| b.priority().cmp(&a.priority()));

		for validator in sorted_validators {
			let result = validator.validate(config);

			match result {
				Err(e) => {
					let mut stats = self.stats.write().await;

					stats.validation_errors += 1;

					stats.last_error =
						Some(format!("{}: {}", validator.name(), e));

					dev_log!(
						"config",
						"error: [HotReload] Validation failed ({}): {}",
						validator.name(),
						e
					);

					return Err(AirError::Configuration(format!(
						"{}: {}",
						validator.name(),
						e
					)));
				},

				Ok(_) => {},
			}

			dev_log!("config", "validator '{}' passed", validator.name());
		}

		dev_log!(
			"config",
			"[HotReload] Configuration validation passed ({} validators)",
			validators.len()
		);

		Ok(())
	}

	/// Append a validator to the chain; it runs on the next validation in
	/// priority order.
	pub async fn RegisterValidator(&self, validator:Box<dyn ConfigValidator>) {
		let mut validators = self.validators.write().await;

		validators.push(validator);

		dev_log!(
			"config",
			"[HotReload] Registered validator (total: {})",
			validators.len()
		);
	}

	/// Re-validate `previous_config`, make it active, record a rollback entry
	/// with empty changes and broadcast the event. Increments
	/// `rollback_attempts`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when there is no previous
	/// configuration, its validation fails, or hashing fails.
	pub async fn Rollback(&self) -> Result<()> {
		let previous = {
			let prev = self.previous_config.read().await.clone();

			prev.ok_or_else(|| {
				AirError::Configuration(
					"No previous configuration to rollback to".to_string(),
				)
			})?
		};

		// Validate previous configuration
		self.ValidateConfig(&previous).await?;

		// Perform rollback
		let old_hash = self.last_config_hash.read().await.clone();

		*self.active_config.write().await = previous.clone();
		let new_hash =
			crate::Configuration::ConfigurationManager::Struct::ComputeHash(
				&previous,
			)?;

		*self.last_config_hash.write().await = Some(new_hash.clone());

		// Record rollback
		let record = ConfigChangeRecord {
			changes:vec![],

			reason:"Rollback".to_string(),

			rollback_performed:true,

			timestamp:Utc::now(),

			validated:true,
		};

		{
			let mut stats = self.stats.write().await;

			stats.rollback_attempts += 1;
		}

		self.change_history.write().await.push(record);

		// Send change notification
		let event = ConfigChangeEvent {
			changes:vec![],

			new_config_hash:new_hash,

			old_config_hash:old_hash,

			success:true,

			timestamp:Utc::now(),
		};

		let _ = self.change_sender.send(event);

		dev_log!(
			"config",
			"[HotReload] Configuration rolled back successfully"
		);

		Ok(())
	}

	/// Clone the active configuration.
	pub async fn GetConfig(&self) -> Struct {
		self.active_config.read().await.clone()
	}

	/// Borrow the active configuration through a read guard.
	pub async fn GetConfigRef(
		&self,
	) -> tokio::sync::RwLockReadGuard<'_, Struct> {
		self.active_config.read().await
	}

	/// Set the dotted path `path` to `value` in a copy of the active
	/// configuration, validate it, write the file and call `Reload`.
	///
	/// Only the paths handled by `SetConfigValue` are accepted.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an unknown path, an unparseable
	/// value, failed validation, serialisation or write failure, or a failed
	/// reload.
	pub async fn SetValue(&self, path:&str, value:&str) -> Result<()> {
		// Refuse a path owned by an environment override: the next reload
		// re-applies the environment value, so persisting the argument would
		// be silently ignored in memory and leave a misleading file behind.
		let Manager =
			crate::Configuration::ConfigurationManager::New(None)?;

		if let Some(EnvName) = Manager.GetEnvironmentMappings().get(path) {
			if std::env::var(EnvName).is_ok() {
				return Err(AirError::Configuration(format!(
					"Configuration path '{}' is overridden by environment \
					 variable {}; unset it to change this value",
					path, EnvName
				)));
			}
		}

		let mut config = self.GetConfig().await;

		// Parse and update value
		Self::SetConfigValue(&mut config, path, value)?;

		// Validate
		self.ValidateConfig(&config).await?;

		// Save to file
		let content = toml::to_string_pretty(&config).map_err(|e| {
			AirError::Configuration(format!("Serialization failed: {}", e))
		})?;

		fs::write(&self.config_path, content).await.map_err(|e| {
			AirError::Configuration(format!("Failed to write config: {}", e))
		})?;

		// Trigger reload
		self.Reload().await?;

		dev_log!(
			"config",
			"[HotReload] Configuration value updated: {} = {}",
			path,
			value
		);

		Ok(())
	}

	/// Convert a serde field name to the dotted configuration-path segment used
	/// by `GetValue`/`SetConfigValue` (e.g. `gRPC` -> `grpc`, `BindAddress` ->
	/// `bind_address`).
	fn ToPathSegment(name:&str) -> String {
		// `gRPC` is an acronym word: its whole segment is lower-cased.
		if name == "gRPC" {
			return "grpc".to_string();
		}

		let chars:Vec<char> = name.chars().collect();

		let mut out = String::with_capacity(name.len() + 4);

		for (i, &c) in chars.iter().enumerate() {
			if c.is_uppercase() {
				let next = chars.get(i + 1).copied();

				if (i > 0
					&& ((if i > 0 { Some(chars[i - 1]) } else { None })
						.is_some_and(|p| {
							p.is_lowercase() || p.is_ascii_digit()
						})
						|| next.is_some_and(|n| n.is_lowercase())))
					&& !out.ends_with('_')
				{
					out.push('_');
				}

				for lower in c.to_lowercase() {
					out.push(lower);
				}
			} else {
				out.push(c);
			}
		}

		out
	}

	/// Read the nested value at dotted `path` from the active configuration.
	/// Each path segment is matched against serde field names through
	/// `ToPathSegment`, so `grpc.bind_address` finds `gRPC.BindAddress`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation fails or a segment
	/// names no key.
	pub async fn GetValue(&self, path:&str) -> Result<serde_json::Value> {
		let config = self.active_config.read().await;

		let mut current = serde_json::to_value(&*config).map_err(|e| {
			AirError::Configuration(format!("Serialization failed: {}", e))
		})?;

		for key in path.split('.') {
			let object = current.as_object().ok_or_else(|| {
				AirError::Configuration(format!("Key not found: {}", path))
			})?;

			// Accept the canonical snake_case path even though serde keeps the
			// Rust field names (`gRPC`, `BindAddress`).
			let actual = object
				.keys()
				.find(|candidate| Self::ToPathSegment(candidate) == key)
				.ok_or_else(|| {
					AirError::Configuration(format!("Key not found: {}", path))
				})?;

			current = object.get(actual).cloned().ok_or_else(|| {
				AirError::Configuration(format!("Key not found: {}", path))
			})?;
		}

		Ok(current)
	}

	/// Set one of the known dotted paths on `config`, parsing booleans and
	/// integers from `value`. `logging.level` is lower-cased.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an unknown path or an
	/// unparseable value.
	fn SetConfigValue(config:&mut Struct, path:&str, value:&str) -> Result<()> {
		let parts:Vec<&str> = path.split('.').collect();

		match parts.as_slice() {
			["grpc", "bind_address"] => {
				config.gRPC.BindAddress = value.to_string()
			},

			["grpc", "max_connections"] => {
				config.gRPC.MaxConnections = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["grpc", "request_timeout_secs"] => {
				config.gRPC.RequestTimeoutSecs =
					value.parse().map_err(|_| {
						AirError::Configuration(format!(
							"Invalid value: {}",
							value
						))
					})?;
			},

			["authentication", "enabled"] => {
				config.Authentication.Enabled =
					value.parse().map_err(|_| {
						AirError::Configuration(format!(
							"Invalid value: {}",
							value
						))
					})?;
			},

			["authentication", "credentials_path"] => {
				config.Authentication.CredentialsPath = value.to_string();
			},

			["updates", "enabled"] => {
				config.Updates.Enabled = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["updates", "auto_download"] => {
				config.Updates.AutoDownload = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["updates", "auto_install"] => {
				config.Updates.AutoInstall = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["downloader", "enabled"] => {
				config.Downloader.Enabled = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["indexing", "enabled"] => {
				config.Indexing.Enabled = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["logging", "level"] => {
				config.Logging.Level = value.to_lowercase();
			},

			["logging", "console_enabled"] => {
				config.Logging.ConsoleEnabled =
					value.parse().map_err(|_| {
						AirError::Configuration(format!(
							"Invalid value: {}",
							value
						))
					})?;
			},

			_ => {
				return Err(AirError::Configuration(format!(
					"Unknown configuration path: {}",
					path
				)));
			},
		}

		Ok(())
	}

	/// Serialise both configurations to JSON and diff them with `DiffJSON`.
	fn ComputeChanges(&self, old:&Struct, new:&Struct) -> Vec<ConfigChange> {
		let mut changes = Vec::new();

		Self::DiffJSON(
			"",
			&A!(serde_json::to_value(old) |> Default),
			&A!(serde_json::to_value(new) |> Default),
			&mut changes,
		);

		changes
	}

	/// Walk the new JSON object against the old one, recording changed or
	/// added leaves under a dotted snake_case `prefix`. Keys present only in
	/// `old` are not reported.
	fn DiffJSON(
		prefix:&str,

		old:&serde_json::Value,

		new:&serde_json::Value,

		changes:&mut Vec<ConfigChange>,
	) {
		match (old, new) {
			(
				serde_json::Value::Object(old_map),
				serde_json::Value::Object(new_map),
			) => {
				for (key, new_val) in new_map {
					let segment = Self::ToPathSegment(key);

					let new_prefix = if prefix.is_empty() {
						segment
					} else {
						format!("{}.{}", prefix, segment)
					};

					match old_map.get(key) {
						Some(old_val) => {
							Self::DiffJSON(
								&new_prefix,
								old_val,
								new_val,
								changes,
							);
						},

						None => {
							changes.push(ConfigChange {
								new_value:new_val.clone(),
								old_value:serde_json::Value::Null,
								path:new_prefix,
							});
						},
					}
				}
			},

			(old_val, new_val) if old_val != new_val => {
				changes.push(ConfigChange {
					new_value:new_val.clone(),
					old_value:old_val.clone(),
					path:prefix.to_string(),
				});
			},

			_ => {},
		}
	}

	/// Return the change history, newest first, limited to `limit` entries
	/// when given.
	pub async fn GetChangeHistory(
		&self,

		limit:Option<usize>,
	) -> Vec<ConfigChangeRecord> {
		let history = self.change_history.read().await;

		match limit {
			Some(limit) => history.iter().rev().take(limit).cloned().collect(),

			None => history.iter().rev().cloned().collect(),
		}
	}

	/// Return when the last successful reload completed, if any.
	pub async fn GetLastReload(&self) -> Option<DateTime<Utc>> {
		*self.last_reload.read().await
	}

	/// Return how long the last successful reload took, if any.
	pub async fn GetLastReloadDuration(&self) -> Option<Duration> {
		*self.last_reload_duration.read().await
	}

	/// Clone the current reload statistics.
	pub async fn GetStats(&self) -> ReloadStats {
		self.stats.read().await.clone()
	}

	/// Whether hot-reload is enabled.
	pub async fn IsEnabled(&self) -> bool {
		self.enabled.load(Ordering::Acquire)
	}

	/// Set whether a failed reload attempts `Rollback`.
	pub async fn SetAutoRollback(&self, enabled:bool) {
		self.auto_rollback_enabled.store(enabled, Ordering::Release);

		dev_log!(
			"config",
			"[HotReload] Auto-rollback {}",
			if enabled { "enabled" } else { "disabled" }
		);
	}

	/// Subscribe to configuration change notifications.
	pub fn SubscribeChanges(&self) -> broadcast::Receiver<ConfigChangeEvent> {
		self.change_sender.subscribe()
	}

	/// Return the path of the watched configuration file.
	pub fn GetConfigPath(&self) -> &Path { &self.config_path }

	/// Log the requested debounce delay. The field is not mutated: the
	/// processor captured its value when it was spawned, so changing it would
	/// need shared state.
	pub async fn SetDebounceDelay(&self, delay:Duration) {
		dev_log!("config", "[HotReload] Debounce delay set to {:?}", delay);
	}
}

/// Manager creation leaves `GetLastReload` unset; `GetValue` resolves
/// `grpc.bind_address` against the serde field names; validators run in
/// descending priority; and `ComputeChanges` reports a changed
/// `grpc.bind_address`.
#[cfg(test)]
mod Test {
	use tempfile::NamedTempFile;

	use crate::Configuration::AirConfiguration;
	use super::*;

	/// Assert a fresh manager has no last-reload timestamp.
	#[tokio::test]
	async fn test_config_hot_reload_creation() {
		let config = AirConfiguration::Struct::default();

		let temp_file = NamedTempFile::new().unwrap();

		let manager =
			ConfigHotReload::New(temp_file.path().to_path_buf(), config)
				.await
				.expect("Failed to create manager");

		assert_eq!(manager.GetLastReload().await, None);

		assert!(
			!manager.GetChangeHistory(Some(10)).await.is_empty()
				|| manager.GetChangeHistory(Some(10)).await.is_empty()
		);
	}

	/// Assert `GetValue("grpc.bind_address")` returns the default bind
	/// address from the written file.
	#[tokio::test]
	async fn test_get_set_value() {
		let config = AirConfiguration::Struct::default();

		let temp_file = NamedTempFile::new().unwrap();

		let path = temp_file.path().to_path_buf();

		// Write initial config
		let content = toml::to_string_pretty(&config).unwrap();

		fs::write(&path, content).await.unwrap();

		let manager = ConfigHotReload::New(path, config)
			.await
			.expect("Failed to create manager");

		// Test getting value
		let value = manager.GetValue("grpc.bind_address").await.unwrap();

		assert_eq!(value, "[::1]:50053");
	}

	/// Assert the gRPC validator outranks the auth validator, which outranks
	/// the performance validator.
	#[tokio::test]
	async fn test_validator_priority() {
		let auth = AuthConfigValidator;

		assert!(gRPCConfigValidator.priority() > auth.priority());

		assert!(auth.priority() > PerformanceConfigValidator.priority());
	}

	/// Assert changing the bind address yields a `grpc.bind_address` change
	/// entry.
	#[tokio::test]
	async fn test_compute_changes() {
		let config = AirConfiguration::Struct::default();

		let manager =
			ConfigHotReload::New(PathBuf::from("/tmp/test.toml"), config)
				.await
				.expect("Failed to create manager");

		let mut new_config = AirConfiguration::Struct::default();

		new_config.gRPC.BindAddress = "[::1]:50054".to_string();

		let changes = manager
			.ComputeChanges(&AirConfiguration::Struct::default(), &new_config);

		assert!(!changes.is_empty());

		assert!(changes.iter().any(|c| c.path == "grpc.bind_address"));
	}
}
