//! # LibraryAir::Daemon::DaemonManager::Generate::Generate::GenerateSystemdService: build a systemd unit running the current executable as `RunAsUser` (or `root`) with `Type=notify` and `Restart=always`

impl DaemonDaemonManager {
	/// Build a systemd unit running the current executable as
	/// `RunAsUser` (or `root`) with `Type=notify` and `Restart=always`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the current executable path cannot
	/// be read.
	pub fn GenerateSystemdService(&self) -> Result<String> {
		let group = self.PlatformInfo.RunAsUser.as_deref().unwrap_or("root");

		Ok(format!(
			include_str!("../../Systemd.service"),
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
