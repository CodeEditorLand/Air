//! # LibraryAir::Logging::ContextLogger::Get::InitializeLoggerWithRotation: build a logger with validated rotation and optional sensitive-data configuration, initialize it and store it globally

/// Build a logger with validated rotation and optional sensitive-data
/// configuration, initialize it and store it globally.
///
/// # Errors
///
/// Returns an error from `WithRotation`, `WithSensitiveFilter` or
/// `Initialize`.
///
/// # Panics
///
/// Panics when `Initialize` installs a subscriber while another global
/// subscriber is already set.
pub fn Fn(
	json_output: bool,

	log_file_path: Option<String>,

	rotation_config: LogRotationConfig,

	sensitive_config: Option<SensitiveDataConfig>,
) -> Result<()> {
	InitializeLoggerWithRotationAndLevel(
		json_output,
		log_file_path,
		rotation_config,
		None,
		sensitive_config,
	)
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
		ContextLogger::Get::InitializeLoggerWithRotationAndLevel::Fn as InitializeLoggerWithRotationAndLevel,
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
