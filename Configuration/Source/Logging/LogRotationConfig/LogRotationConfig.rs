//! # LibraryAir::Logging::LogRotationConfig::LogRotationConfig: configuration for log rotation and management

pub mod ImplDefault;

pub mod Validate;

pub mod ToTracingRotation;

/// Configuration for log rotation and management
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogRotationConfiguration {
	/// Maximum size of a single log file in bytes before rotation
	pub MaxFileSizeBytes: u64,

	/// Maximum number of rotated log files to retain
	pub MaxFiles: usize,

	/// Rotation strategy (daily, hourly, never)
	pub Rotation: LogRotation,

	/// Whether to compress rotated log files
	pub Compress: bool,

	/// Log directory path
	pub LogDirectory: String,

	/// Log file name prefix
	pub LogFilePrefix: String,
}

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tracing_appender::rolling::Rotation;

use crate::{
	Logging::LogRotationConfig::LogRotation::LogRotationConfigurationLogRotation as LogRotation,
	Result,
	dev_log,
};
