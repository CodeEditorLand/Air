//! # LibraryAir::Daemon::DaemonManager::Cleanup::Clear::GetStatus: build a status snapshot from the flags, the PID file and the platform info

impl DaemonDaemonManager {
	/// Build a status snapshot from the flags, the PID file and the platform
	/// info.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn GetStatus(&self) -> Result<DaemonStatus> {
		let IsRunning = self.IsRunning().await;

		let PIDFileExists = self.PIDFilePath.exists();

		let pid = if PIDFileExists {
			fs::read_to_string(&self.PIDFilePath).ok().and_then(|content| {
				content.split('|').next().and_then(|s| s.trim().parse().ok())
			})
		} else {
			None
		};

		Ok(DaemonStatus {
			IsRunning,
			PID: pid,
			PIDFileExists,
			Platform: self.PlatformInfo.Platform.clone(),
			ServiceName: self.PlatformInfo.ServiceName.clone(),
			ShutdownRequested: self.IsShutdownRequested().await,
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
