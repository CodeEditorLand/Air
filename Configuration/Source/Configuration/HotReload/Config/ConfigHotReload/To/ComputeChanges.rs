//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::To::ComputeChanges: serialise both configurations to JSON and diff them with `DiffJSON`

impl ConfigurationHotReload {
	/// Serialise both configurations to JSON and diff them with `DiffJSON`.
	pub(crate) fn ComputeChanges(
		&self,

		old: &AirConfig,

		new: &AirConfig,
	) -> Vec<ConfigChange> {
		let mut changes = Vec::new();

		Self::DiffJSON(
			"",
			&A!(serde_json::to_value(old) |> Default),
			&A!(serde_json::to_value(new) |> Default),
			&mut changes,
		);

		changes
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
			ConfigChange::ConfigurationChange as ConfigChange,
			ConfigHotReload::ConfigurationHotReload,
		},
	},
	Result,
	dev_log,
};
