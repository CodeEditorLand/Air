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
use crate::Configuration::HotReload::Config::ConfigValidator::Trait as ConfigValidator;
use crate::Configuration::HotReload::Config::ConfigHotReload::Struct;

impl Struct {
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
}
