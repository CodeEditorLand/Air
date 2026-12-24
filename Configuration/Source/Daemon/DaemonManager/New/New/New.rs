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
use sha2::{Digest, Sha256};
use crate::AirError;
use crate::Daemon::DaemonStatus::Struct as DaemonStatus;
use crate::Daemon::Platform::Enum as Platform;
use crate::Daemon::PlatformInfo::Struct as PlatformInfo;
use crate::Result;
use crate::dev_log;
use crate::Daemon::DaemonManager::Struct;

impl Struct {
	/// Create a manager for `PIDFilePath`, or the platform default when
	/// `None`, with platform info detected and both flags cleared.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub fn New(PIDFilePath:Option<PathBuf>) -> Result<Self> {
		let PIDFilePath =
			PIDFilePath.unwrap_or_else(|| Self::DefaultPIDFilePath());

		let PlatformInfo = Self::DetectPlatformInfo();

		Ok(Self {
			IsRunning:Arc::new(AtomicBool::new(false)),
			PIDChecksum:Arc::new(Mutex::new(None)),
			PIDFilePath,
			PidLock:Arc::new(Mutex::new(())),
			PlatformInfo,
			ShutdownRequested:Arc::new(AtomicBool::new(false)),
		})
	}
}
