use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};
use serde::{Deserialize, Serialize};
use tracing_appender::rolling::Rotation;
use crate::Result;
use crate::dev_log;
use crate::Logging::LogRotationConfig::LogRotation::Enum as LogRotation;
use crate::Logging::LogRotationConfig::LogRotation::Enum;

impl Default for Enum {
	fn default() -> Self { Self::Daily }
}
