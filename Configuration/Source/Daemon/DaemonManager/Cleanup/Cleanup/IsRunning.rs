//! # LibraryAir::Daemon::DaemonManager::Cleanup::Cleanup::IsRunning: read the `IsRunning` flag

impl DaemonDaemonManager {
	/// Read the `IsRunning` flag.
	pub async fn IsRunning(&self) -> bool {
		self.IsRunning.load(Ordering::Acquire)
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
