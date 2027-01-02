//! # LibraryAir::Logging::ContextLogger::Get::InitializeLogger: build, initialize and store the global logger with the given output flags and optional file path

/// Build, initialize and store the global logger with the given output
/// flags and optional file path.
///
/// # Errors
///
/// Returns the error from `ContextLogger::Initialize`.
///
/// # Panics
///
/// Panics when `Initialize` installs a subscriber while another global
/// subscriber is already set.
pub fn Fn(json_output: bool, log_file_path: Option<String>) -> Result<()> {
	InitializeLoggerWithLevel(json_output, log_file_path, None)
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
		ContextLogger::Get::InitializeLoggerWithLevel::Fn as InitializeLoggerWithLevel,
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
