//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Trigger::SetValue: set the dotted path `path` to `value` in a copy of the active configuration, validate it, write the file and call `Reload`

impl ConfigurationHotReload {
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
	pub async fn SetValue(&self, path: &str, value: &str) -> Result<()> {
		// Refuse a path owned by an environment override: the next reload
		// re-applies the environment value, so persisting the argument would
		// be silently ignored in memory and leave a misleading file behind.
		let Manager =
			crate::Configuration::ConfigurationManager::New::Fn(None)?;

		if let Some(EnvName) = Manager.GetEnvironmentMappings().get(path) {
			if Hosted::Environment::Read::String(EnvName).is_some() {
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
