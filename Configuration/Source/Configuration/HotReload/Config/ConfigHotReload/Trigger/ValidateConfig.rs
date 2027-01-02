//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Trigger::ValidateConfig: run every registered validator against `config` in descending `priority` order, stopping at the first error and incrementing `validation_errors`

impl ConfigurationHotReload {
	/// Run every registered validator against `config` in descending
	/// `priority` order, stopping at the first error and incrementing
	/// `validation_errors`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` as `<validator name>: <error>`.
	pub(crate) async fn ValidateConfig(
		&self,

		config: &AirConfig,
	) -> Result<()> {
		let validators = self.validators.read().await;

		// Sort validators by priority (higher first)
		let mut sorted_validators: Vec<_> = validators.iter().collect();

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
		HotReload::Config::ConfigHotReload::ConfigurationHotReload,
	},
	Result,
	dev_log,
};
