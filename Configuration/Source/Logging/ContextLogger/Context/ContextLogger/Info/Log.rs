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
use crate::Logging::LogContext::GetLogContext::Fn as GetLogContext;
use crate::Logging::LogContext::LogContext::Struct as LogContext;
use crate::Logging::LogManager::Struct as LogManager;
use crate::Logging::LogRotationConfig::LogRotation::Enum as LogRotation;
use crate::Logging::LogRotationConfig::LogRotationConfig::Struct as LogRotationConfig;
use crate::Logging::SensitiveDataConfig::Struct as SensitiveDataConfig;
use crate::Logging::SensitiveDataFilter::Struct as SensitiveDataFilter;
use crate::Result;
use crate::dev_log;
use crate::Logging::ContextLogger::Context::ContextLogger::Struct;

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
