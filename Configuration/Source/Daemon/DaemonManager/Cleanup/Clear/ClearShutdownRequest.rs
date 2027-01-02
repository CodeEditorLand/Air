//! # LibraryAir::Daemon::DaemonManager::Cleanup::Clear::ClearShutdownRequest: clear the shutdown-requested flag

impl DaemonDaemonManager {
	/// Clear the shutdown-requested flag.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn ClearShutdownRequest(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Clearing shutdown request");

		self.ShutdownRequested.store(false, Ordering::Release);

		Ok(())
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
