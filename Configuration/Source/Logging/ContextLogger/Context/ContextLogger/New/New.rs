impl Struct {

	/// Create a logger with the given output flags and a default
	/// sensitive-data filter.
	pub fn New(json_output:bool, log_file_path:Option<String>) -> Self {
		Self {
			initialized:Arc::new(AtomicBool::new(false)),

			json_output,

			log_level:None,

			log_file_path,

			rotation_config:None,

			sensitive_filter:Arc::new(SensitiveDataFilter::default()),
		}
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
