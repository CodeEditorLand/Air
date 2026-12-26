/// Build a logger with validated rotation, an optional configured log level
/// and optional sensitive-data configuration, initialize it and store it
/// globally.
///
/// # Errors
///
/// Returns an error from `WithRotation`, `WithSensitiveFilter` or
/// `Initialize`.
///
/// # Panics
///
/// Panics when `Initialize` installs a subscriber while another global
/// subscriber is already set.
pub fn Fn(
	json_output:bool,

	log_file_path:Option<String>,

	rotation_config:LogRotationConfig,

	log_level:Option<String>,

	sensitive_config:Option<SensitiveDataConfig>,
) -> Result<()> {

	let mut logger = ContextLogger::WithRotation(
		json_output,

		log_file_path,

		rotation_config,
	)?;

	logger = logger.WithLevel(log_level);

	match sensitive_config {
		Some(sensitive_config) => {
			logger = logger.WithSensitiveFilter(sensitive_config)?;
		},

		None => {},
	}

	logger.Initialize()?;

	let _old = LoggerInstance.set(logger);

	Ok(())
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
		ContextLogger::Context::{
			ContextLogger::Struct as ContextLogger,
			LoggerInstance::Const as LoggerInstance,
		},
		LogContext::{
			GetLogContext::Fn as GetLogContext,
			LogContext::Struct as LogContext,
		},
		LogManager::Struct as LogManager,
		LogRotationConfig::{
			LogRotation::Enum as LogRotation,
			LogRotationConfig::Struct as LogRotationConfig,
		},
		SensitiveDataConfig::Struct as SensitiveDataConfig,
		SensitiveDataFilter::Struct as SensitiveDataFilter,
	},
	Result,
	dev_log,
};
