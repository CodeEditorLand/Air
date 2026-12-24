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
			PID:pid,
			PIDFileExists,
			Platform:self.PlatformInfo.Platform.clone(),
			ServiceName:self.PlatformInfo.ServiceName.clone(),
			ShutdownRequested:self.IsShutdownRequested().await,
		})
	}
}
