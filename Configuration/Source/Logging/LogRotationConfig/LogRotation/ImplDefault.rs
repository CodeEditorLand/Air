impl Default for Enum {
	fn default() -> Self { Self::Daily }
}

use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}, time::{SystemTime, UNIX_EPOCH}};

use serde::{Deserialize, Serialize};
use tracing_appender::rolling::Rotation;

use crate::{
	Logging::LogRotationConfig::LogRotation::{Enum as LogRotation, Enum},
	Result,
	dev_log,
};

