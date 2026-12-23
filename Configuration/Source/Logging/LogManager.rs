//! # LibraryAir::Logging::LogManager: log file rotation and cleanup
//!
//! ## Contract
//!
//! - `LogManager`: holds the rotation policy, the current log path behind
//!   `Arc<Mutex<Option<PathBuf>>>` and the current size behind
//!   `Arc<AtomicU64>`; rotation helpers are private except `new`,
//!   `SetCurrentFile`, `RecordWrite` and `RotateNow`.
//! - `LogManager::new(<Config>) -> Result<Self>`: validates `<Config>` with
//!   `LogRotationConfig::Validate` and creates `LogDirectory` with
//!   `std::fs::create_dir_all`.
//! - `ShouldRotate(&self) -> bool`: `true` when `CurrentSize` has reached
//!   `MaxFileSizeBytes`.
//! - `Rotate(&self) -> Result<()>`: renames the current file to
//!   `<Path>.<Epoch>.log`, calls `CompressFile` when `Compress` is set, calls
//!   `CleanupOldLogs`, and stores `0` in `CurrentSize`.
//! - `RotateNow(&self) -> Result<()>`: public wrapper around `Rotate` used by
//!   the context logger for time-based rotation.
//! - `CleanupOldLogs(&self) -> Result<()>`: keeps the `MaxFiles` newest `.log`
//!   and `.gz` files whose names start with `LogFilePrefix` in `LogDirectory`
//!   and removes the rest; returns `Ok(())` when the directory does not exist.
//! - `MUST NOT` create the directory or rename a file when `Validate` fails
//!   (mechanism: `?` on `Result`).
//! - Refuses `<Config>` with `MaxFileSizeBytes` of 0 or above 10 GB, or
//!   `MaxFiles` of 0 or above 365, when `Validate` returns `AirError::Internal`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `CompressFile(<Path>)` gzips a rotated log to `<Path>.gz` and removes the
//!   original; a read, write or remove failure is an `AirError::FileSystem`
//!   error.
//! - `SetCurrentFile(<Path>)` records the file being written so `Rotate` can
//!   rename it; `RecordWrite(<Bytes>)` advances `CurrentSize` and calls
//!   `Rotate` when the size reaches `MaxFileSizeBytes`.
//! - `CleanupOldLogs` ignores per-file metadata and removal errors; only a
//!   `read_dir` failure returns `Err`.
//! - `new(Config)` is public and validates `Config` and creates the directory.
//! - The rotation policy is captured at construction: `LogDirectory`,
//!   `MaxFileSizeBytes`, `MaxFiles`, `Compress` and `LogFilePrefix` cannot be
//!   changed on a live manager. A hot-reloaded `Logging.FilePath`/`Level` or
//!   rotation setting is therefore startup-only and needs a daemon restart
//!   (Air's `Binary` owns the reload decision and logs that limit).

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
	Logging::LogRotationConfig::LogRotationConfig,
	Result,
	dev_log,
};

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
	pub fn new(Config:LogRotationConfig) -> Result<Self> {
		Config.Validate()?;

		// Ensure log directory exists
		std::fs::create_dir_all(&Config.LogDirectory)?;

		Ok(Self {
			Config,

			CurrentFile:Arc::new(Mutex::new(None)),

			CurrentSize:Arc::new(AtomicU64::new(0)),
		})
	}

	/// Set the file currently being written so `Rotate` can rename it.
	pub fn SetCurrentFile(&self, path:&Path) {
		if let Ok(mut Current) = self.CurrentFile.lock() {
			*Current = Some(path.to_path_buf());
		}
	}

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

	/// Public entry point for callers that rotate on a schedule (for example
	/// the context logger's daily rotation); renames and cleans up the current
	/// file exactly like `Rotate`.
	///
	/// # Errors
	///
	/// Returns the same errors as `Rotate`.
	pub fn RotateNow(&self) -> Result<()> { self.Rotate() }

	/// Gzip the rotated log at `path` to `<path>.gz` and remove the original.
	fn CompressFile(&self, path:&str) -> crate::Result<()> {
		let Source = std::fs::File::open(path).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to open rotated log {}: {}",
				path, e
			))
		})?;

		let TargetPath = format!("{}.gz", path);

		let mut Encoder = flate2::write::GzEncoder::new(
			std::fs::File::create(&TargetPath).map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create compressed log {}: {}",
					TargetPath, e
				))
			})?,
			flate2::Compression::default(),
		);

		std::io::copy(&mut std::io::BufReader::new(Source), &mut Encoder)
			.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to compress rotated log {}: {}",
					path, e
				))
			})?;

		Encoder.finish().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to finish compressed log {}: {}",
				TargetPath, e
			))
		})?;

		std::fs::remove_file(path).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to remove rotated log {}: {}",
				path, e
			))
		})?;

		Ok(())
	}

	/// Keep the `MaxFiles` newest `.log` files in `LogDirectory` whose names
	/// start with `LogFilePrefix` and remove the rest; `.gz` files produced by
	/// compression count as rotated logs too. Returns `Ok(())` when the
	/// directory does not exist.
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
				let Name = e
					.path()
					.file_name()
					.and_then(|Name| Name.to_str())
					.unwrap_or("")
					.to_string();

				let PrefixMatches = self.Config.LogFilePrefix.is_empty()
					|| Name.starts_with(self.Config.LogFilePrefix.as_str());

				PrefixMatches
					&& e.path()
						.extension()
						.and_then(|s| s.to_str())
						.map(|ext| ext == "log" || ext == "gz")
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
