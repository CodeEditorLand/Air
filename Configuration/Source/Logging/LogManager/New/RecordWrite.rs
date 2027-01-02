//! # LibraryAir::Logging::LogManager::New::RecordWrite: record `bytes` written to the current file; when the recorded size reaches `MaxFileSizeBytes`, `Rotate` runs immediately

impl LoggingLogManager {
	/// Record `bytes` written to the current file; when the recorded size
	/// reaches `MaxFileSizeBytes`, `Rotate` runs immediately.
	///
	/// # Errors
	///
	/// Returns the error from `Rotate` when rotation is triggered and fails.
	pub fn RecordWrite(&self, bytes: usize) -> Result<()> {
		if (self.CurrentSize.fetch_add(bytes as u64, Ordering::AcqRel)
			+ bytes as u64)
			>= self.Config.MaxFileSizeBytes
		{
			self.Rotate()?;
		}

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
