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
use crate::Logging::ContextLogger::Context::RotatingFileWriter::Struct as RotatingFileWriter;
use crate::Logging::ContextLogger::Context::RotatingFileWriter::Struct;

impl std::io::Write for Struct {
	fn write(&mut self, Buf:&[u8]) -> std::io::Result<usize> {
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
