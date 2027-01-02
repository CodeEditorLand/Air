//! # LibraryAir::Logging::ContextLogger::Context::ContextLogger::Info::Error: filter the message and log it through `dev_log!` with an `error: ` prefix and the current context fields when set

impl ContextContextLogger {
	/// Filter the message and log it through `dev_log!` with an `error: `
	/// prefix and the current context fields when set.
	pub fn Error(&self, message: impl Into<String>) {
		self.Log(message, "error: ");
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
