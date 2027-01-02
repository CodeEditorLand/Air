//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::Trigger::RegisterValidator: append a validator to the chain; it runs on the next validation in priority order

impl ConfigurationHotReload {
	/// Append a validator to the chain; it runs on the next validation in
	/// priority order.
	pub async fn RegisterValidator(&self, validator: Box<dyn ConfigValidator>) {
		let mut validators = self.validators.write().await;

		validators.push(validator);

		dev_log!(
			"config",
			"[HotReload] Registered validator (total: {})",
			validators.len()
		);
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
		ConfigValidator::ConfigurationValidator as ConfigValidator,
	},
	Result,
	dev_log,
};
