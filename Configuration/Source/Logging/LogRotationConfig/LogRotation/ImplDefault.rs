//! # LibraryAir::Logging::LogRotationConfig::LogRotation::ImplDefault: `Default` for `LogRotationConfigurationLogRotation`

impl Default for LogRotationConfigurationLogRotation {
	fn default() -> Self { Self::Daily }
}

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tracing_appender::rolling::Rotation;

use crate::{
	Logging::LogRotationConfig::LogRotation::{
		LogRotationConfigurationLogRotation as LogRotation,
		LogRotationConfigurationLogRotation,
	},
	Result,
	dev_log,
};
