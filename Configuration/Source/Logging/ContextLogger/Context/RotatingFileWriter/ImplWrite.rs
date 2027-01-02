//! # LibraryAir::Logging::ContextLogger::Context::RotatingFileWriter::ImplWrite: `Write` for `RotatingFileWriter`

impl std::io::Write for ContextRotatingFileWriter {
	fn write(&mut self, Buf: &[u8]) -> std::io::Result<usize> {
		if self.Rotation != LogRotation::Never {
			let Period = Self::CurrentPeriod(self.Rotation);

			if Period != self.LastPeriod {
				self.LastPeriod = Period;

				let _ = self.Manager.RotateNow();
			}
		}

		let mut File = std::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(&self.Path)?;

		let Written = File.write(Buf)?;

		drop(File);

		let _ = self.Manager.RecordWrite(Written);

		Ok(Written)
	}

	fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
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
		ContextLogger::Context::RotatingFileWriter::{
			ContextRotatingFileWriter as RotatingFileWriter,
			ContextRotatingFileWriter,
		},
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
