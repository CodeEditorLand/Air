//! # LibraryAir::Logging::ContextLogger::Context::ContextLogger::New::WithRotation: validate and store `rotation_config` alongside the output flags

impl ContextContextLogger {
	/// Validate and store `rotation_config` alongside the output flags.
	///
	/// # Errors
	///
	/// Returns the error from `LogRotationConfig::Validate`.
	pub fn WithRotation(
		json_output: bool,

		log_file_path: Option<String>,

		rotation_config: LogRotationConfig,
	) -> Result<Self> {
		rotation_config.Validate()?;

		Ok(Self {
			initialized: Arc::new(AtomicBool::new(false)),
			json_output,
			log_level: None,
			log_file_path,
			rotation_config: Some(rotation_config),
			sensitive_filter: Arc::new(SensitiveDataFilter::default()),
		})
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
