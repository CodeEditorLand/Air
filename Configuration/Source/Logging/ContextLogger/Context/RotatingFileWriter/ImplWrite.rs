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
			Struct as RotatingFileWriter,
			Struct,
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
