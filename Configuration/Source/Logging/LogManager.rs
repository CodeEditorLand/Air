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

pub mod New;

pub mod Rotate;

/// Log file manager holding the rotation policy and the shared current file
/// path and size.
pub struct LoggingLogManager {
	/// Rotation policy and log directory.
	Config: LogRotationConfig,

	/// Path of the file currently written, shared behind a mutex; `None`
	/// until a caller sets it.
	CurrentFile: Arc<Mutex<Option<PathBuf>>>,

	/// Bytes written to the current file, shared atomically.
	CurrentSize: Arc<AtomicU64>,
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
	Logging::LogRotationConfig::LogRotationConfig::LogRotationConfiguration as LogRotationConfig,
	Result,
	dev_log,
};
