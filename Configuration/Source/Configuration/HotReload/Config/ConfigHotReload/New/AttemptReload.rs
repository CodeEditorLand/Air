//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::New::AttemptReload: perform one reload attempt: read and parse the file, validate it, compare its hash with the active one, then swap, record the change and broadcast the event

impl ConfigurationHotReload {
	/// Perform one reload attempt: read and parse the file, validate it,
	/// compare its hash with the active one, then swap, record the change and
	/// broadcast the event. Read and parse failures increment `parse_errors`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the file cannot be read or
	/// parsed, validation fails, hashing fails or a status update fails.
	pub(crate) async fn AttemptReload(&self) -> Result<()> {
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

		let mut new_config: AirConfig =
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
			crate::Configuration::ConfigurationManager::New::Fn(None)?;

		Manager.ApplyEnvironmentOverrides(&mut new_config)?;

		Manager.SchemaValidate(&new_config)?;

		// Validate new configuration
		self.ValidateConfig(&new_config).await?;

		// Check for actual changes
		let new_hash =
			crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ComputeHash(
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
			changes: changes.clone(),

			reason: "Reload".to_string(),

			rollback_performed: false,

			timestamp: Utc::now(),

			validated: true,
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

			new_config_hash: new_hash,

			old_config_hash: current_hash,

			success: true,

			timestamp: Utc::now(),
		};

		let _ = self.change_sender.send(event);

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
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		HotReload::Config::{
			ConfigChangeEvent::ConfigurationChangeEvent as ConfigChangeEvent,
			ConfigChangeRecord::ConfigurationChangeRecord as ConfigChangeRecord,
			ConfigHotReload::ConfigurationHotReload,
		},
	},
	Result,
	dev_log,
};
