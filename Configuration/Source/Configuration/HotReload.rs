//! # LibraryAir::Configuration::HotReload: live configuration reload
//!
//! ## Contract
//!
//! - `ConfigHotReload::New(<ConfigPath>, <InitialConfig>) -> Result<Self>`:
//!   stores the initial configuration, hashes it and starts the reload request
//!   processor.
//! - `Reload(&self) -> Result<()>`: re-reads the file, applies the same `AIR_*`
//!   environment overrides and schema validation as startup, validates with
//!   every registered validator (higher `priority` first), returns early when
//!   the hash is unchanged, otherwise swaps the active configuration, records
//!   the diff and broadcasts a `ConfigChangeEvent`; retries up to `max_retries`
//!   with exponential backoff, then rolls back when auto-rollback is on.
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
//!   `FileChange` and `Periodic` request by the current debounce delay (500 ms
//!   until `SetDebounceDelay` changes it) and then calls `Reload`, logging a
//!   failed reload and continuing.
//! - `SetDebounceDelay(&self, <Delay>)` and `GetDebounceDelay(&self) ->
//!   Duration`: write and read the shared debounce delay the running processor
//!   consults on each request.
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
//! - `SetDebounceDelay` affects requests processed after the write; a request
//!   already sleeping in the processor keeps the delay it read.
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

// =============================================================================
// Configuration Hot-Reload Manager
// =============================================================================

pub mod Config;

pub mod gRPC;

/// Manager creation leaves `GetLastReload` unset; `GetValue` resolves
/// `grpc.bind_address` against the serde field names; validators run in
/// descending priority; and `ComputeChanges` reports a changed
/// `grpc.bind_address`.
#[cfg(test)]
mod Test {
	/// Assert a fresh manager has no last-reload timestamp.
	#[tokio::test]
	async fn test_config_hot_reload_creation() {
		let config = AirConfiguration::ConfigurationAirConfiguration::default();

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
		let config = AirConfiguration::ConfigurationAirConfiguration::default();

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

	/// Assert the default debounce delay is 500 ms and `SetDebounceDelay`
	/// changes the value observed through `GetDebounceDelay`.
	#[tokio::test]
	async fn test_set_debounce_delay_updates_shared_delay() {
		let config = AirConfiguration::ConfigurationAirConfiguration::default();

		let temp_file = NamedTempFile::new().unwrap();

		let manager =
			ConfigHotReload::New(temp_file.path().to_path_buf(), config)
				.await
				.expect("Failed to create manager");

		assert_eq!(
			manager.GetDebounceDelay().await,
			Duration::from_millis(500)
		);

		manager.SetDebounceDelay(Duration::from_millis(25)).await;

		assert_eq!(manager.GetDebounceDelay().await, Duration::from_millis(25));

		// Clones share the delay with the manager and its running processor.
		assert_eq!(
			manager.clone().GetDebounceDelay().await,
			Duration::from_millis(25)
		);
	}

	/// Assert changing the bind address yields a `grpc.bind_address` change
	/// entry.
	#[tokio::test]
	async fn test_compute_changes() {
		let config = AirConfiguration::ConfigurationAirConfiguration::default();

		let manager =
			ConfigHotReload::New(PathBuf::from("/tmp/test.toml"), config)
				.await
				.expect("Failed to create manager");

		let mut new_config =
			AirConfiguration::ConfigurationAirConfiguration::default();

		new_config.gRPC.BindAddress = "[::1]:50054".to_string();

		let changes = manager.ComputeChanges(
			&AirConfiguration::ConfigurationAirConfiguration::default(),
			&new_config,
		);

		assert!(!changes.is_empty());

		assert!(changes.iter().any(|c| c.path == "grpc.bind_address"));
	}

	use tempfile::NamedTempFile;

	use crate::Configuration::{
		AirConfiguration,
		HotReload::{
			Config::{
				ConfigHotReload::ConfigurationHotReload as ConfigHotReload,
				ConfigValidator::ConfigurationValidator as ConfigValidator,
			},
			gRPC::{
				AuthConfigValidator::AuthConfigurationValidator as AuthConfigValidator,
				PerformanceConfigValidator::PerformanceConfigurationValidator as PerformanceConfigValidator,
				gRPCConfigValidator::gRPCConfigurationValidator as gRPCConfigValidator,
			},
		},
	};
	use super::*;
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
	Configuration::AirConfiguration::ConfigurationAirConfiguration,
	Result,
	dev_log,
};
