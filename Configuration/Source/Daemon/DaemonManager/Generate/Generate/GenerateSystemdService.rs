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
	/// Build a systemd unit running the current executable as
	/// `RunAsUser` (or `root`) with `Type=notify` and `Restart=always`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the current executable path cannot
	/// be read.
	fn GenerateSystemdService(&self) -> Result<String> {
		let group = self.PlatformInfo.RunAsUser.as_deref().unwrap_or("root");

		Ok(format!(
			include_str!("DaemonManager/Systemd.service"),
			std::env::current_exe()
				.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to get executable path: {}",
						e
					))
				})?
				.display(),
			self.PlatformInfo.RunAsUser.as_deref().unwrap_or("root"),
			group
		))
	}
}
