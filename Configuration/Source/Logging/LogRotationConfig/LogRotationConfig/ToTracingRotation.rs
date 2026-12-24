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
use crate::Logging::LogRotationConfig::LogRotationConfig::Struct;

impl Struct {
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
