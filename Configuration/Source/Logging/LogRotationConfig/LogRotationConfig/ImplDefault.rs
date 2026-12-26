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

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use tracing_appender::rolling::Rotation;

use crate::{
	Logging::LogRotationConfig::{
		LogRotation::Enum as LogRotation,
		LogRotationConfig::{Struct as LogRotationConfig, Struct},
	},
	Result,
	dev_log,
};
