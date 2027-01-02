//! # LibraryAir::Logging::ContextLogger::Context::ContextLogger::Info::Log: filter the message and log it under `prefix` with the current context fields when set

impl ContextContextLogger {
	/// Filter the message and log it under `prefix` with the current context
	/// fields when set.
	pub fn Log(&self, message: impl Into<String>, prefix: &str) {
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
