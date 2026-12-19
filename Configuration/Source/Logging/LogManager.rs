//! # Air::Logging::LogManager: log file rotation and cleanup
//!
//! ## Contract
//!
//! - `LogManager`: holds the rotation policy, the current log path behind
//!   `Arc<Mutex<Option<PathBuf>>>` and the current size behind
//!   `Arc<AtomicU64>`; every method is private.
//! - `LogManager::new(<Config>) -> Result<Self>`: validates `<Config>` with
//!   `LogRotationConfig::Validate` and creates `LogDirectory` with
//!   `std::fs::create_dir_all`.
//! - `ShouldRotate(&self) -> bool`: `true` when `CurrentSize` has reached
//!   `MaxFileSizeBytes`.
//! - `Rotate(&self) -> Result<()>`: renames the current file to
//!   `<Path>.<Epoch>.log`, calls `CompressFile` when `Compress` is set, calls
//!   `CleanupOldLogs`, and stores `0` in `CurrentSize`.
//! - `CleanupOldLogs(&self) -> Result<()>`: keeps the `MaxFiles` newest `.log`
//!   files in `LogDirectory` and removes the rest; returns `Ok(())` when the
//!   directory does not exist.
//! - `MUST NOT` create the directory or rename a file when `Validate` fails
//!   (mechanism: `?` on `Result`).
//! - Refuses `<Config>` with `MaxFileSizeBytes` of 0 or above 10 GB, or
//!   `MaxFiles` of 0 or above 365, when `Validate` returns `AirError::Internal`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `CompressFile` is a stub: a rotated file is never compressed.
//! - `CurrentFile` starts as `None` and nothing sets it after construction, so
//!   `Rotate` renames nothing and only resets `CurrentSize`.
//! - `CurrentSize` is never advanced by this file; `ShouldRotate` stays `false`
//!   until a caller stores a size.
//! - `CleanupOldLogs` ignores per-file metadata and removal errors; only a
//!   `read_dir` failure returns `Err`.
//! - No public constructor: `new` is private, so the type cannot be built
//!   outside this module.

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU64, Ordering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use crate::{Logging::LogRotationConfig::LogRotationConfig, Result, dev_log};

/// Log file manager holding the rotation policy and the shared current file
/// path and size.
pub struct LogManager {
	/// Rotation policy and log directory.
	Config:LogRotationConfig,

	/// Path of the file currently written, shared behind a mutex; `None`
	/// until a caller sets it.
	CurrentFile:Arc<Mutex<Option<PathBuf>>>,

	/// Bytes written to the current file, shared atomically.
	CurrentSize:Arc<AtomicU64>,
}

impl LogManager {
	/// Validate `Config` and create `Config.LogDirectory`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when `Config.Validate` fails and the
	/// filesystem error when the directory cannot be created.
	fn new(Config:LogRotationConfig) -> Result<Self> {
		Config.Validate()?;

		// Ensure log directory exists
		std::fs::create_dir_all(&Config.LogDirectory)?;

		Ok(Self {
			Config,

			CurrentFile:Arc::new(Mutex::new(None)),

			CurrentSize:Arc::new(AtomicU64::new(0)),
		})
	}

	/// `true` when `CurrentSize` has reached `MaxFileSizeBytes`.
	fn ShouldRotate(&self) -> bool {
		self.CurrentSize.load(Ordering::Acquire) >= self.Config.MaxFileSizeBytes
	}

	/// Rename the current file to a timestamped name, compress it when
	/// enabled, clean up old logs and reset the recorded size to `0`.
	///
	/// # Errors
	///
	/// Returns an error when the mutex cannot be locked, the rename fails, or
	/// `CleanupOldLogs` cannot read the directory.
	fn Rotate(&self) -> Result<()> {
		let CurrentFile = A!(Locked(self.CurrentFile));

		match *CurrentFile {
			Some(ref FilePath) => {
				// Rename current file with timestamp
				let Timestamp = A!(Since(SystemTime::now()));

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

	/// No-op compression hook: the rotated file is left uncompressed.
	///
	/// Always returns `Ok(())`; `path` is ignored.
	fn CompressFile(&self, path:&str) -> crate::Result<()> {
		// Stub: no compression is performed.
		let _ = path;

		Ok(())
	}

	/// Keep the `MaxFiles` newest `.log` files in `LogDirectory` and remove
	/// the rest; returns `Ok(())` when the directory does not exist.
	///
	/// # Errors
	///
	/// Returns the filesystem error when `LogDirectory` cannot be read.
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
