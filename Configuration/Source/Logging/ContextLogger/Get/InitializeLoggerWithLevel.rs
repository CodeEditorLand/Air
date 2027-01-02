//! # LibraryAir::Logging::ContextLogger::Get::InitializeLoggerWithLevel: build, initialize and store the global logger with an optional configured log level

/// Build, initialize and store the global logger with an optional configured
/// log level.
///
/// # Errors
///
/// Returns the error from `ContextLogger::Initialize`.
///
/// # Panics
///
/// Panics when `Initialize` installs a subscriber while another global
/// subscriber is already set.
pub fn Fn(
	json_output: bool,

	log_file_path: Option<String>,

	log_level: Option<String>,
) -> Result<()> {
	let logger =
		ContextLogger::New(json_output, log_file_path).WithLevel(log_level);

	logger.Initialize()?;

	let _old = LoggerInstance.set(logger);

	Ok(())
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
