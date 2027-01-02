//! # LibraryAir::Daemon::DaemonManager::Cleanup::Clear::IsShutdownRequested: read the shutdown-requested flag

impl DaemonDaemonManager {
	/// Read the shutdown-requested flag.
	pub async fn IsShutdownRequested(&self) -> bool {
		self.ShutdownRequested.load(Ordering::Acquire)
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
