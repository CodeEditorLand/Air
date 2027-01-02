//! # LibraryAir::Logging::ContextLogger::Context::RotatingFileWriter::CurrentPeriod: return the current period index for `Rotation`; `Never` returns `0`

impl ContextRotatingFileWriter {
	/// Return the current period index for `Rotation`; `Never` returns `0`.
	pub fn CurrentPeriod(Rotation: LogRotation) -> u64 {
		let Seconds = Hosted::Time::Now_Seconds::Fn();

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
		ContextLogger::Context::RotatingFileWriter::ContextRotatingFileWriter,
		LogContext::{
			GetLogContext::Fn as GetLogContext,
			LogContext::LogContextLogContext as LogContext,
		},
		LogManager::LoggingLogManager as LogManager,
		LogRotationConfig::{
			LogRotation::LogRotationConfigurationLogRotation as LogRotation,
			LogRotationConfig::LogRotationConfiguration as LogRotationConfig,
		},
		SensitiveDataConfig::SensitiveDataConfiguration as SensitiveDataConfig,
		SensitiveDataFilter::LoggingSensitiveDataFilter as SensitiveDataFilter,
	},
	Result,
	dev_log,
};
