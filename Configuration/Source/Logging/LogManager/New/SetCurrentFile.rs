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
	/// Set the file currently being written so `Rotate` can rename it.
	pub fn SetCurrentFile(&self, path:&Path) {
		if let Ok(mut Current) = self.CurrentFile.lock() {
			*Current = Some(path.to_path_buf());
		}
	}
}
