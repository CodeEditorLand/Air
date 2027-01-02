//! # LibraryAir::Logging::ContextLogger::Context::ContextLogger: context-aware logger holding output flags, an optional rotation configuration and the sensitive-data filter

pub mod New;

pub mod Info;

/// Context-aware logger holding output flags, an optional rotation
/// configuration and the sensitive-data filter.
#[derive(Debug, Clone)]
pub struct ContextContextLogger {
	/// Whether `Initialize` installs the JSON tracing format.
	json_output: bool,

	/// Optional log file path used for the daily appender.
	log_file_path: Option<String>,

	/// Validated rotation configuration used by `Initialize` when a file path
	/// is set.
	rotation_config: Option<LogRotationConfig>,

	/// Optional configured log level; `None` falls back to `RUST_LOG` plus
	/// `INFO`.
	log_level: Option<String>,

	/// Filter applied to every message before logging.
	sensitive_filter: Arc<SensitiveDataFilter>,

	/// Whether this logger instance has installed the subscriber.
	initialized: Arc<AtomicBool>,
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
