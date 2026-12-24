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
}
