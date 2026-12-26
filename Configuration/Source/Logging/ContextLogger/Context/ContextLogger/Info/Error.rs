impl Struct {

	/// Filter the message and log it through `dev_log!` with an `error: `
	/// prefix and the current context fields when set.
	pub fn Error(&self, message:impl Into<String>) {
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
