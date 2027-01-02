//! # LibraryAir::Logging::ContextLogger::Context::ContextLogger::New::WithSensitiveFilter: replace the sensitive-data filter with one built from `Config`

impl ContextContextLogger {
	/// Replace the sensitive-data filter with one built from `Config`.
	///
	/// # Errors
	///
	/// Returns the error from `SensitiveDataFilter::new`.
	pub fn WithSensitiveFilter(
		mut self,

		Config: SensitiveDataConfig,
	) -> Result<Self> {
		self.sensitive_filter = Arc::new(SensitiveDataFilter::new(Config)?);

		Ok(self)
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
