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

use crate::{
	Logging::{
		ContextLogger::Context::RotatingFileWriter::Struct,
		LogContext::{
			GetLogContext::Fn as GetLogContext,
			LogContext::Struct as LogContext,
		},
		LogManager::Struct as LogManager,
		LogRotationConfig::{
			LogRotation::Enum as LogRotation,
			LogRotationConfig::Struct as LogRotationConfig,
		},
		SensitiveDataConfig::Struct as SensitiveDataConfig,
		SensitiveDataFilter::Struct as SensitiveDataFilter,
	},
	Result,
	dev_log,
};
