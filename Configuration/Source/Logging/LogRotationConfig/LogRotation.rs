//! # LibraryAir::Logging::LogRotationConfig::LogRotation: log rotation strategies

pub mod ImplDefault;

/// Log rotation strategies
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum LogRotationConfigurationLogRotation {
	/// Rotate daily
	Daily,

	/// Rotate every hour
	Hourly,

	/// Rotate every minute (for debugging)
	Minutely,

	/// Never rotate automatically
	Never,
}

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tracing_appender::rolling::Rotation;

use crate::{Result, dev_log};
