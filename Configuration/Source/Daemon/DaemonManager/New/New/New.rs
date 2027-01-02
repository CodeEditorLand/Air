//! # LibraryAir::Daemon::DaemonManager::New::New::New: create a manager for `PIDFilePath`, or the platform default when `None`, with platform info detected and both flags cleared

impl DaemonDaemonManager {
	/// Create a manager for `PIDFilePath`, or the platform default when
	/// `None`, with platform info detected and both flags cleared.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub fn New(PIDFilePath: Option<PathBuf>) -> Result<Self> {
		let PIDFilePath =
			PIDFilePath.unwrap_or_else(|| Self::DefaultPIDFilePath());

		let PlatformInfo = Self::DetectPlatformInfo();

		Ok(Self {
			IsRunning: Arc::new(AtomicBool::new(false)),
			PIDChecksum: Arc::new(Mutex::new(None)),
			PIDFilePath,
			PIDLock: Arc::new(Mutex::new(())),
			PlatformInfo,
			ShutdownRequested: Arc::new(AtomicBool::new(false)),
		})
	}
}

use std::{
	fs,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use tokio::sync::Mutex;

use crate::{
	AirError,
	Daemon::{
		DaemonManager::DaemonDaemonManager,
		DaemonStatus::DaemonDaemonStatus as DaemonStatus,
		Platform::DaemonPlatformEnum as Platform,
		PlatformInfo::DaemonPlatformInfo as PlatformInfo,
	},
	Result,
	dev_log,
};
