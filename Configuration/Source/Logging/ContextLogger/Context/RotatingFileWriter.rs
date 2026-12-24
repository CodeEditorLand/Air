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

pub mod New;

pub mod CurrentPeriod;

pub mod ImplWrite;

/// File writer that appends through `LogManager` so the configured rotation
/// policy (size, time, compression and retention) applies to tracing output.
pub struct Struct {
	/// Current log file path.
	Path:PathBuf,

	/// Rotation and retention policy shared with the writer.
	Manager:Arc<LogManager>,

	/// Time-based rotation strategy.
	Rotation:LogRotation,

	/// Period number of the last write, used to detect a time boundary.
	LastPeriod:u64,
}
