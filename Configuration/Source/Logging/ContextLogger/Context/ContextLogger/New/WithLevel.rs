//! # LibraryAir::Logging::ContextLogger::Context::ContextLogger::New::WithLevel: store the configured log level; an empty or whitespace-only value clears it so `Initialize` falls back to the environment filter

impl ContextContextLogger {
	/// Store the configured log level; an empty or whitespace-only value
	/// clears it so `Initialize` falls back to the environment filter.
	pub fn WithLevel(mut self, log_level: Option<String>) -> Self {
		self.log_level = log_level
			.map(|Level| Level.trim().to_string())
			.filter(|Level| !Level.is_empty());

		self
	}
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
		ContextLogger::Context::ContextLogger::ContextContextLogger,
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
