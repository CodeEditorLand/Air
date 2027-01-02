//! # LibraryAir::Daemon::DaemonManager::Cleanup::Cleanup::RequestShutdown: set the shutdown-requested flag so `AcquireLock` refuses

impl DaemonDaemonManager {
	/// Set the shutdown-requested flag so `AcquireLock` refuses.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn RequestShutdown(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Requesting graceful shutdown...");

		self.ShutdownRequested.store(true, Ordering::Release);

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
