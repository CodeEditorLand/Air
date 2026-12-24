use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};
use crate::AirError;
use crate::Logging::LogRotationConfig::LogRotationConfig::Struct as LogRotationConfig;
use crate::Result;
use crate::dev_log;
use crate::Logging::LogManager::Struct;

impl Struct {
	/// Record `bytes` written to the current file; when the recorded size
	/// reaches `MaxFileSizeBytes`, `Rotate` runs immediately.
	///
	/// # Errors
	///
	/// Returns the error from `Rotate` when rotation is triggered and fails.
	pub fn RecordWrite(&self, bytes:usize) -> Result<()> {
		if (self.CurrentSize.fetch_add(bytes as u64, Ordering::AcqRel)
			+ bytes as u64)
			>= self.Config.MaxFileSizeBytes
		{
			self.Rotate()?;
		}

		Ok(())
	}
}
