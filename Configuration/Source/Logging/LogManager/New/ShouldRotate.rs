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
	/// `true` when `CurrentSize` has reached `MaxFileSizeBytes`.
	fn ShouldRotate(&self) -> bool {
		self.CurrentSize.load(Ordering::Acquire) >= self.Config.MaxFileSizeBytes
	}
}
