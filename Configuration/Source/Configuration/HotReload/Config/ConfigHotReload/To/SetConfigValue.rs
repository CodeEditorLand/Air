//! # LibraryAir::Configuration::HotReload::Config::ConfigHotReload::To::SetConfigValue: set one of the known dotted paths on `config`, parsing booleans and integers from `value`

impl ConfigurationHotReload {
	/// Set one of the known dotted paths on `config`, parsing booleans and
	/// integers from `value`. `logging.level` is lower-cased.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an unknown path or an
	/// unparseable value.
	pub(crate) fn SetConfigValue(
		config: &mut AirConfig,

		path: &str,

		value: &str,
	) -> Result<()> {
		let parts: Vec<&str> = path.split('.').collect();

		match parts.as_slice() {
			["grpc", "bind_address"] => {
				config.gRPC.BindAddress = value.to_string()
			},

			["grpc", "max_connections"] => {
				config.gRPC.MaxConnections = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["grpc", "request_timeout_secs"] => {
				config.gRPC.RequestTimeoutSecs =
					value.parse().map_err(|_| {
						AirError::Configuration(format!(
							"Invalid value: {}",
							value
						))
					})?;
			},

			["authentication", "enabled"] => {
				config.Authentication.Enabled =
					value.parse().map_err(|_| {
						AirError::Configuration(format!(
							"Invalid value: {}",
							value
						))
					})?;
			},

			["authentication", "credentials_path"] => {
				config.Authentication.CredentialsPath = value.to_string();
			},

			["updates", "enabled"] => {
				config.Updates.Enabled = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["updates", "auto_download"] => {
				config.Updates.AutoDownload = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["updates", "auto_install"] => {
				config.Updates.AutoInstall = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["downloader", "enabled"] => {
				config.Downloader.Enabled = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["indexing", "enabled"] => {
				config.Indexing.Enabled = value.parse().map_err(|_| {
					AirError::Configuration(format!("Invalid value: {}", value))
				})?;
			},

			["logging", "level"] => {
				config.Logging.Level = value.to_lowercase();
			},

			["logging", "console_enabled"] => {
				config.Logging.ConsoleEnabled =
					value.parse().map_err(|_| {
						AirError::Configuration(format!(
							"Invalid value: {}",
							value
						))
					})?;
			},

			_ => {
				return Err(AirError::Configuration(format!(
					"Unknown configuration path: {}",
					path
				)));
			},
		}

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
