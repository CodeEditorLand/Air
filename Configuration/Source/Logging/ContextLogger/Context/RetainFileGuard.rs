//! # LibraryAir::Logging::ContextLogger::Context::RetainFileGuard: store `Guard` in the process-wide slot, replacing and dropping any previous guard

/// Store `Guard` in the process-wide slot, replacing and dropping any
/// previous guard.
pub fn Fn(Guard: tracing_appender::non_blocking::WorkerGuard) {
	if let Ok(mut Slot) = FileWriterGuard.lock() {
		*Slot = Some(Guard);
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
		ContextLogger::Context::FileWriterGuard::Const as FileWriterGuard,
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
