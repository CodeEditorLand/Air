impl Struct {
	/// Install the service file for the detected platform: writes
	/// `/etc/systemd/system/<ServiceName>.service` or
	/// `/Library/LaunchDaemons/<ServiceName>.plist` (or the Windows XML).
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the generated content fails the
	/// format check, `FileSystem` when writing, renaming or setting
	/// permissions fails, and `ServiceUnavailable` for `Unknown` or
	/// non-Windows `Windows`.
	pub async fn InstallService(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Installing system service...");

		match self.PlatformInfo.Platform {
			Platform::Linux => self.InstallSystemdService().await,

			Platform::MacOS => self.InstallLaunchdService().await,

			#[cfg(target_os = "windows")]
			Platform::Windows => self.InstallWindowsService().await,

			#[cfg(not(target_os = "windows"))]
			Platform::Windows => {
				Err(AirError::ServiceUnavailable(
					"Windows service installation not available on this \
					 platform"
						.to_string(),
				))
			},

			Platform::Unknown => {
				Err(AirError::ServiceUnavailable(
					"Unknown platform, cannot install service".to_string(),
				))
			},
		}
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
use sha2::{Digest, Sha256};
use crate::AirError;
use crate::Daemon::DaemonStatus::Struct as DaemonStatus;
use crate::Daemon::Platform::Enum as Platform;
use crate::Daemon::PlatformInfo::Struct as PlatformInfo;
use crate::Result;
use crate::dev_log;
use crate::Daemon::DaemonManager::Struct;
