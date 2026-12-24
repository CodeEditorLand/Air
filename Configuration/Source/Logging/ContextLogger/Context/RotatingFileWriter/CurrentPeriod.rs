use std::{
	io::Write as _,
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};
use tracing_subscriber::{fmt::format::FmtSpan, prelude::*};
use tracing_appender::rolling::Rotation;
use crate::Logging::LogContext::GetLogContext::Fn as GetLogContext;
use crate::Logging::LogContext::LogContext::Struct as LogContext;
use crate::Logging::LogManager::Struct as LogManager;
use crate::Logging::LogRotationConfig::LogRotation::Enum as LogRotation;
use crate::Logging::LogRotationConfig::LogRotationConfig::Struct as LogRotationConfig;
use crate::Logging::SensitiveDataConfig::Struct as SensitiveDataConfig;
use crate::Logging::SensitiveDataFilter::Struct as SensitiveDataFilter;
use crate::Result;
use crate::dev_log;
use crate::Logging::ContextLogger::Context::RotatingFileWriter::Struct;

impl Struct {
	/// Return the current period index for `Rotation`; `Never` returns `0`.
	pub fn CurrentPeriod(Rotation:LogRotation) -> u64 {
		let Seconds = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|Elapsed| Elapsed.as_secs())
			.unwrap_or(0);

		match Rotation {
			LogRotation::Minutely => Seconds / 60,

			LogRotation::Hourly => Seconds / 3_600,

			LogRotation::Daily => Seconds / 86_400,

			LogRotation::Never => 0,
		}
	}
}
