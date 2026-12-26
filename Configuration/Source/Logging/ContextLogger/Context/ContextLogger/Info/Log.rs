impl Struct {

	/// Filter the message and log it under `prefix` with the current context
	/// fields when set.
	pub fn Log(&self, message:impl Into<String>, prefix:&str) {
		let msg = self.sensitive_filter.Filter(&message.into());

		match GetLogContext() {
			Some(Context) => {
				Compositional::Logged!(
					dev_log,

					"air",

					"{}[{}] req={} trace={} span={} {}",

					prefix,

					Context.Operation,

					Context.RequestID,

					Context.TraceID,

					Context.SpanID,

					msg
				);
			},

			None => {
				Compositional::Logged!(dev_log, "air", "{}{}", prefix, msg);
			},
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
