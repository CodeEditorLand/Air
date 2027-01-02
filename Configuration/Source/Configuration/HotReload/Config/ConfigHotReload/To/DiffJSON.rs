//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::To::DiffJSON: walk the new JSON object against the old one, recording changed or added leaves under a dotted snake_case `prefix`

impl ConfigurationHotReload {
	/// Walk the new JSON object against the old one, recording changed or
	/// added leaves under a dotted snake_case `prefix`. Keys present only in
	/// `old` are not reported.
	pub(crate) fn DiffJSON(
		prefix: &str,

		old: &serde_json::Value,

		new: &serde_json::Value,

		changes: &mut Vec<ConfigChange>,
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
								new_value: new_val.clone(),
								old_value: serde_json::Value::Null,
								path: new_prefix,
							});
						},
					}
				}
			},

			(old_val, new_val) if old_val != new_val => {
				changes.push(ConfigChange {
					new_value: new_val.clone(),
					old_value: old_val.clone(),
					path: prefix.to_string(),
				});
			},

			_ => {},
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
		ConfigChange::ConfigurationChange as ConfigChange,
		ConfigHotReload::ConfigurationHotReload,
	},
	Result,
	dev_log,
};
