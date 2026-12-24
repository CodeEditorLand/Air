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
pub fn Fn(
	json_output:bool,

	log_file_path:Option<String>,
) -> Result<()> {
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
use crate::Logging::LogContext::GetLogContext::Fn as GetLogContext;
use crate::Logging::LogContext::LogContext::Struct as LogContext;
use crate::Logging::LogManager::Struct as LogManager;
use crate::Logging::LogRotationConfig::LogRotation::Enum as LogRotation;
use crate::Logging::LogRotationConfig::LogRotationConfig::Struct as LogRotationConfig;
use crate::Logging::SensitiveDataConfig::Struct as SensitiveDataConfig;
use crate::Logging::SensitiveDataFilter::Struct as SensitiveDataFilter;
use crate::Result;
use crate::dev_log;
use crate::Logging::ContextLogger::Get::InitializeLoggerWithLevel::Fn as InitializeLoggerWithLevel;
