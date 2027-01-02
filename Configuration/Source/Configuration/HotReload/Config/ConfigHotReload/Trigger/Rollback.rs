//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Trigger::Rollback: re-validate `previous_config`, make it active, record a rollback entry with empty changes and broadcast the event

impl ConfigurationHotReload {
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
			crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ComputeHash(
				&previous,
			)?;

		*self.last_config_hash.write().await = Some(new_hash.clone());

		// Record rollback
		let record = ConfigChangeRecord {
			changes: vec![],

			reason: "Rollback".to_string(),

			rollback_performed: true,

			timestamp: Utc::now(),

			validated: true,
		};

		{
			let mut stats = self.stats.write().await;

			stats.rollback_attempts += 1;
		}

		self.change_history.write().await.push(record);

		// Send change notification
		let event = ConfigChangeEvent {
			changes: vec![],

			new_config_hash: new_hash,

			old_config_hash: old_hash,

			success: true,

			timestamp: Utc::now(),
		};

		let _ = self.change_sender.send(event);

		dev_log!(
			"config",
			"[HotReload] Configuration rolled back successfully"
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
		ConfigChangeEvent::ConfigurationChangeEvent as ConfigChangeEvent,
		ConfigChangeRecord::ConfigurationChangeRecord as ConfigChangeRecord,
		ConfigHotReload::ConfigurationHotReload,
	},
	Result,
	dev_log,
};
