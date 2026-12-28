impl Struct {

	/// Validate and store `rotation_config` alongside the output flags.
	///
	/// # Errors
	///
	/// Returns the error from `LogRotationConfig::Validate`.
	pub fn WithRotation(
		json_output:bool,

		log_file_path:Option<String>,

		rotation_config:LogRotationConfig,
	) -> Result<Self> {
		rotation_config.Validate()?;

		Ok(Self {
			initialized:Arc::new(AtomicBool::new(false)),
			json_output,
			log_level:None,
			log_file_path,
			rotation_config:Some(rotation_config),
			sensitive_filter:Arc::new(SensitiveDataFilter::default()),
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
		ContextLogger::Context::ContextLogger::Struct,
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
