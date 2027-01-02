//! # LibraryAir::Logging::LogManager::Rotate::RotateNow: public entry point for callers that rotate on a schedule (for example the context logger's daily rotation); renames and cleans up the current file exactly like `Rotate`

impl LoggingLogManager {
	/// Public entry point for callers that rotate on a schedule (for example
	/// the context logger's daily rotation); renames and cleans up the current
	/// file exactly like `Rotate`.
	///
	/// # Errors
	///
	/// Returns the same errors as `Rotate`.
	pub fn RotateNow(&self) -> Result<()> { self.Rotate() }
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
