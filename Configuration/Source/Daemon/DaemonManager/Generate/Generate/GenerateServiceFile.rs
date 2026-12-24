impl Struct {
	/// Generate the service file text for the detected platform.
	///
	/// # Errors
	///
	/// Returns `AirError::ServiceUnavailable` for `Platform::Unknown` or
	/// `Platform::Windows` on a non-Windows target, and `FileSystem` when the
	/// current executable path cannot be read on Linux.
	pub fn GenerateServiceFile(&self) -> Result<String> {
		match self.PlatformInfo.Platform {
			Platform::Linux => self.GenerateSystemdService(),

			Platform::MacOS => self.GenerateLaunchdService(),

			#[cfg(target_os = "windows")]
			Platform::Windows => self.GenerateWindowsService(),

			#[cfg(not(target_os = "windows"))]
			Platform::Windows => {
				Err(AirError::ServiceUnavailable(
					"Windows service generation not available on this platform"
						.to_string(),
				))
			},

			Platform::Unknown => {
				Err(AirError::ServiceUnavailable(
					"Unknown platform, cannot generate service file"
						.to_string(),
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
