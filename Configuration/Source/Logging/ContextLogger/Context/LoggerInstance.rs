//! # LibraryAir::Logging::ContextLogger::Context::LoggerInstance: global logger instance, initialized on first access

/// Global logger instance, initialized on first access.
pub static Const: std::sync::OnceLock<ContextLogger> =
	std::sync::OnceLock::new();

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
		ContextLogger::Context::ContextLogger::ContextContextLogger as ContextLogger,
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
