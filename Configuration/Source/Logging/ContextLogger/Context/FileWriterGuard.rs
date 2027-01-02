//! # LibraryAir::Logging::ContextLogger::Context::FileWriterGuard: process-wide holder for the non-blocking file writer's `WorkerGuard`

/// Process-wide holder for the non-blocking file writer's `WorkerGuard`.
///
/// The guard must outlive `Initialize`; dropping it stops the writer worker
/// and the daemon would stop writing to its log file after startup.
pub static Const: Mutex<Option<tracing_appender::non_blocking::WorkerGuard>> =
	Mutex::new(None);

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
