//! # LibraryAir::Logging::LogManager::New::ShouldRotate: `true` when `CurrentSize` has reached `MaxFileSizeBytes`

impl LoggingLogManager {
	/// `true` when `CurrentSize` has reached `MaxFileSizeBytes`.
	fn ShouldRotate(&self) -> bool {
		self.CurrentSize.load(Ordering::Acquire) >= self.Config.MaxFileSizeBytes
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
