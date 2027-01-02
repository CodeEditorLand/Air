//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::To::GetChangeHistory: return the change history, newest first, limited to `limit` entries when given

impl ConfigurationHotReload {
	/// Return the change history, newest first, limited to `limit` entries
	/// when given.
	pub async fn GetChangeHistory(
		&self,

		limit: Option<usize>,
	) -> Vec<ConfigChangeRecord> {
		let history = self.change_history.read().await;

		match limit {
			Some(limit) => history.iter().rev().take(limit).cloned().collect(),

			None => history.iter().rev().cloned().collect(),
		}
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
		ConfigChangeRecord::ConfigurationChangeRecord as ConfigChangeRecord,
		ConfigHotReload::ConfigurationHotReload,
	},
	Result,
	dev_log,
};
