//! # LibraryAir::Logging::LogRotationConfig::LogRotationConfig::ToTracingRotation: map `Rotation` to the `tracing_appender` rotation; `Minutely` and `Never` both become `Rotation::NEVER`

impl LogRotationConfiguration {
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

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tracing_appender::rolling::Rotation;

use crate::{
	Logging::LogRotationConfig::{
		LogRotation::LogRotationConfigurationLogRotation as LogRotation,
		LogRotationConfig::LogRotationConfiguration,
	},
	Result,
	dev_log,
};
