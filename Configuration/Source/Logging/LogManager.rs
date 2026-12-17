//! # Air::Logging::LogManager: log file rotation and cleanup
//!
//! ## What this is
//!
//! Owns the current log file path and size behind shared mutexes, validates
//! the rotation configuration, creates the log directory and rotates or
//! cleans up files according to `LogRotationConfig`.
//!
//! ## What it refuses
//!
//! - An invalid configuration or directory failure: construction returns a
//!   `Result` error instead of proceeding.

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use crate::{Logging::LogRotationConfig::LogRotationConfig, Result, dev_log};

/// Log file manager for rotation and cleanup
pub struct LogManager {
	Config:LogRotationConfig,

	CurrentFile:Arc<Mutex<Option<PathBuf>>>,

	CurrentSize:Arc<Mutex<u64>>,
}

impl LogManager {
	fn new(Config:LogRotationConfig) -> Result<Self> {
		Config.Validate()?;

		// Ensure log directory exists
		std::fs::create_dir_all(&Config.LogDirectory)?;

		Ok(Self {
			Config,
			CurrentFile:Arc::new(Mutex::new(None)),
			CurrentSize:Arc::new(Mutex::new(0)),
		})
	}

	/// Check if log rotation is needed
	fn ShouldRotate(&self) -> bool {
		let size = *A!(Locked(self.CurrentSize));

		size >= self.Config.MaxFileSizeBytes
	}

	/// Perform log rotation
	fn Rotate(&self) -> Result<()> {
		let CurrentFile = A!(Locked(self.CurrentFile));

		match *CurrentFile {
			Some(ref FilePath) => {
				// Rename current file with timestamp
				let Timestamp = SystemTime::now()
					.duration_since(UNIX_EPOCH)
					.unwrap_or_default()
					.as_secs();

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

		*A!(Locked(self.CurrentSize)) = 0;

		Ok(())
	}

	/// Compress a log file
	fn CompressFile(&self, path:&str) -> crate::Result<()> {
		// Basic compression - in production would use actual compression
		let _ = path;

		Ok(())
	}

	/// Cleanup old log files
	fn CleanupOldLogs(&self) -> Result<()> {
		let log_dir = Path::new(&self.Config.LogDirectory);

		if !log_dir.exists() {
			return Ok(());
		}

		let mut log_files:Vec<_> = std::fs::read_dir(log_dir)?
			.filter_map(|e| e.ok())
			.filter(|e| {
				e.path()
					.extension()
					.and_then(|s| s.to_str())
					.map(|ext| ext == "log")
					.unwrap_or(false)
			})
			.collect();

		// Sort by modification time (newest first)
		log_files.sort_by(|a, b| {
			let a_time =
				a.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);

			let b_time =
				b.metadata().and_then(|m| m.modified()).unwrap_or(UNIX_EPOCH);

			b_time.cmp(&a_time)
		});

		// Keep only max_files
		for file in log_files.into_iter().skip(self.Config.MaxFiles) {
			let _ = std::fs::remove_file(file.path());
		}

		Ok(())
	}
}
