//! # LibraryAir::Daemon::DaemonManager::Generate::Generate2::InstallService: install the service file for the detected platform: writes `/etc/systemd/system/<ServiceName>.service` or `/Library/LaunchDaemons/<ServiceName>.plist` (or the Windows XML)

impl DaemonDaemonManager {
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
