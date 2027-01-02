//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::To::GetValue: read the nested value at dotted `path` from the active configuration

impl ConfigurationHotReload {
	/// Read the nested value at dotted `path` from the active configuration.
	/// Each path segment is matched against serde field names through
	/// `ToPathSegment`, so `grpc.bind_address` finds `gRPC.BindAddress`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation fails or a segment
	/// names no key.
	pub async fn GetValue(&self, path: &str) -> Result<serde_json::Value> {
		let config = self.active_config.read().await;

		let mut current = serde_json::to_value(&*config).map_err(|e| {
			AirError::Configuration(format!("Serialization failed: {}", e))
		})?;

		for key in path.split('.') {
			let object = current.as_object().ok_or_else(|| {
				AirError::Configuration(format!("Key not found: {}", path))
			})?;

			// Accept the canonical snake_case path even though serde keeps the
			// Rust field names (`gRPC`, `BindAddress`).
			let actual = object
				.keys()
				.find(|candidate| Self::ToPathSegment(candidate) == key)
				.ok_or_else(|| {
					AirError::Configuration(format!("Key not found: {}", path))
				})?;

			current = object.get(actual).cloned().ok_or_else(|| {
				AirError::Configuration(format!("Key not found: {}", path))
			})?;
		}

		Ok(current)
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
