//! # LibraryAir::Daemon::DaemonManager::Install::Install::UninstallService: remove the service file for the detected platform

impl DaemonDaemonManager {
	/// Remove the service file for the detected platform.
	///
	/// # Errors
	///
	/// Returns `AirError::ServiceUnavailable` for `Unknown` or non-Windows
	/// `Windows`. A missing service file is logged, not an error.
	pub async fn UninstallService(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Uninstalling system service...");

		match self.PlatformInfo.Platform {
			Platform::Linux => self.UninstallSystemdService().await,

			Platform::MacOS => self.UninstallLaunchdService().await,

			#[cfg(target_os = "windows")]
			Platform::Windows => self.UninstallWindowsService().await,

			#[cfg(not(target_os = "windows"))]
			Platform::Windows => {
				Err(AirError::ServiceUnavailable(
					"Windows service uninstallation not available on this \
					 platform"
						.to_string(),
				))
			},

			Platform::Unknown => {
				Err(AirError::ServiceUnavailable(
					"Unknown platform, cannot uninstall service".to_string(),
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
