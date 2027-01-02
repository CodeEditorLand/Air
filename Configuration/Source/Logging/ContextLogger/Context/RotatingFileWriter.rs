//! # LibraryAir::Logging::ContextLogger::Context::RotatingFileWriter: file writer that appends through `LogManager` so the configured rotation policy (size, time, compression and retention) applies to tracing output

pub mod New;

pub mod CurrentPeriod;

pub mod ImplWrite;

/// File writer that appends through `LogManager` so the configured rotation
/// policy (size, time, compression and retention) applies to tracing output.
pub struct ContextRotatingFileWriter {
	/// Current log file path.
	Path: PathBuf,

	/// Rotation and retention policy shared with the writer.
	Manager: Arc<LogManager>,

	/// Time-based rotation strategy.
	Rotation: LogRotation,

	/// Period number of the last write, used to detect a time boundary.
	LastPeriod: u64,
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
