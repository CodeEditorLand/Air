//! # LibraryAir::Logging::ContextLogger::Get::GetLogger: return the global logger, initializing a text logger with no file on first access

/// Return the global logger, initializing a text logger with no file on
/// first access.
pub fn Fn() -> &'static ContextLogger {
	LoggerInstance.get_or_init(|| ContextLogger::New(false, None))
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
		ContextLogger::Context::{
			ContextLogger::ContextContextLogger as ContextLogger,
			LoggerInstance::Const as LoggerInstance,
		},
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
