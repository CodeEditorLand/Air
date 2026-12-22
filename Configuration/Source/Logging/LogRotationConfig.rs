//! # LibraryAir::Logging::LogRotationConfig: log rotation policy
//!
//! ## Contract
//!
//! - `LogRotationConfig { MaxFileSizeBytes, MaxFiles, Rotation, Compress,
//!   LogDirectory, LogFilePrefix }`: serializable rotation policy; `Default`
//!   sets 100 MB, 30 files, `Daily`, compression on, `./Log` and prefix `Air`.
//! - `LogRotation { Daily, Hourly, Minutely, Never }`: rotation strategy;
//!   `Default` is `Daily`.
//! - `LogRotationConfig::Validate(&self) -> Result<()>`: refuses
//!   `MaxFileSizeBytes` of 0 or above 10 GB and `MaxFiles` of 0 or above 365.
//! - `LogRotationConfig::ToTracingRotation(&self) -> Rotation`: maps `Daily` to
//!   `DAILY`, `Hourly` to `HOURLY`, and both `Minutely` and `Never` to `NEVER`.
//! - Refuses `<Config>` with an out-of-range `MaxFileSizeBytes` or `MaxFiles`
//!   when `Validate` returns `AirError::Internal` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Validate` checks only `MaxFileSizeBytes` and `MaxFiles`; it does not
//!   check `LogDirectory`, `LogFilePrefix` or the rotation strategy.
//! - `ToTracingRotation` has no minutely rotation: `Minutely` becomes `NEVER`.

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use tracing_appender::rolling::Rotation;

use crate::{Result, dev_log};

/// Configuration for log rotation and management
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogRotationConfig {

	/// Maximum size of a single log file in bytes before rotation
	pub MaxFileSizeBytes:u64,

	/// Maximum number of rotated log files to retain
	pub MaxFiles:usize,

	/// Rotation strategy (daily, hourly, never)
	pub Rotation:LogRotation,

	/// Whether to compress rotated log files
	pub Compress:bool,

	/// Log directory path
	pub LogDirectory:String,

	/// Log file name prefix
	pub LogFilePrefix:String,
}

/// Log rotation strategies
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum LogRotation {

	/// Rotate daily
	Daily,

	/// Rotate every hour
	Hourly,

	/// Rotate every minute (for debugging)
	Minutely,

	/// Never rotate automatically
	Never,
}

impl Default for LogRotation {

	fn default() -> Self { Self::Daily }
}

impl Default for LogRotationConfig {

	fn default() -> Self {
		Self {
			Compress:true,

			LogDirectory:"./Log".to_string(),

			LogFilePrefix:"Air".to_string(),

			MaxFileSizeBytes:100 * 1024 * 1024, // 100 MB

			MaxFiles:30, // Keep 30 days of logs

			Rotation:LogRotation::Daily,
		}
	}
}

impl LogRotationConfig {

	/// Refuse `MaxFileSizeBytes` of 0 or above 10 GB and `MaxFiles` of 0 or
	/// above 365.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` for the first field out of range.
	pub fn Validate(&self) -> Result<()> {
		if self.MaxFileSizeBytes == 0 {
			return Err("MaxFileSizeBytes must be greater than 0".into());
		}

		if self.MaxFileSizeBytes > 10 * 1024 * 1024 * 1024 {
			// Max 10 GB
			return Err("MaxFileSizeBytes cannot exceed 10 GB".into());
		}

		if self.MaxFiles == 0 {
			return Err("MaxFiles must be greater than 0".into());
		}

		if self.MaxFiles > 365 {
			// Max 1 year retention
			return Err("MaxFiles cannot exceed 365".into());
		}

		Ok(())
	}

	/// Map `Rotation` to the `tracing_appender` rotation; `Minutely` and
	/// `Never` both become `Rotation::NEVER`.
	pub fn ToTracingRotation(&self) -> Rotation {
		match self.Rotation {
			LogRotation::Daily => Rotation::DAILY,

			LogRotation::Hourly => Rotation::HOURLY,

			LogRotation::Minutely => Rotation::NEVER, // No minutely support

			LogRotation::Never => Rotation::NEVER,
		}
	}
}
