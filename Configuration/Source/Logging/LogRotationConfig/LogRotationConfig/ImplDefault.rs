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
use crate::Logging::LogRotationConfig::LogRotationConfig::Struct as LogRotationConfig;
use crate::Logging::LogRotationConfig::LogRotationConfig::Struct;

impl Default for Struct {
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
