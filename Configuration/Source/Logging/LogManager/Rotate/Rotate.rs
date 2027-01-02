//! # LibraryAir::Logging::LogManager::Rotate::Rotate: rename the current file to a timestamped name, compress it when enabled, clean up old logs and reset the recorded size to `0`

impl LoggingLogManager {
	/// Rename the current file to a timestamped name, compress it when
	/// enabled, clean up old logs and reset the recorded size to `0`.
	///
	/// # Errors
	///
	/// Returns an error when the mutex cannot be locked, the rename fails, or
	/// `CleanupOldLogs` cannot read the directory.
	pub fn Rotate(&self) -> Result<()> {
		let CurrentFile = A!(Locked(self.CurrentFile));

		match *CurrentFile {
			Some(ref FilePath) => {
				// Rename current file with timestamp
				let Timestamp = Hosted::Time::Now_Seconds::Fn();

				let RotatedPath =
					format!("{}.{}.log", FilePath.display(), Timestamp);

				std::fs::rename(FilePath, &RotatedPath)?;

				// Compress if enabled
				if self.Config.Compress {
					self.CompressFile(&RotatedPath)?;
				}

				// Cleanup old log files
				self.CleanupOldLogs()?;
			},

			None => {},
		}

		self.CurrentSize.store(0, Ordering::Release);

		Ok(())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use crate::{
	AirError,
	Logging::{
		LogManager::LoggingLogManager,
		LogRotationConfig::LogRotationConfig::LogRotationConfiguration as LogRotationConfig,
	},
	Result,
	dev_log,
};
