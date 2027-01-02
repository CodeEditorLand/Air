//! # LibraryAir::Logging::LogManager::New::SetCurrentFile: set the file currently being written so `Rotate` can rename it

impl LoggingLogManager {
	/// Set the file currently being written so `Rotate` can rename it.
	pub fn SetCurrentFile(&self, path: &Path) {
		if let Ok(mut Current) = self.CurrentFile.lock() {
			*Current = Some(path.to_path_buf());
		}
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
