//! # LibraryAir::Daemon::DaemonManager::Cleanup::Cleanup::ReleaseLock: take the PID lock, clear `IsRunning` and the checksum, remove the PID file when present and remove any `.tmp` sibling

impl DaemonDaemonManager {
	/// Take the PID lock, clear `IsRunning` and the checksum, remove the PID
	/// file when present and remove any `.tmp` sibling.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the PID file exists but cannot be
	/// removed; the temp-file removal is best-effort.
	pub async fn ReleaseLock(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Releasing daemon lock...");

		// Acquire lock for atomic cleanup
		let _lock = self.PIDLock.lock().await;

		// Set running state before cleanup
		self.IsRunning.store(false, Ordering::Release);

		// Clear checksum
		*self.PIDChecksum.lock().await = None;

		// Remove PID file with validation
		if self.PIDFilePath.exists() {
			match fs::remove_file(&self.PIDFilePath) {
				Ok(_) => {
					dev_log!(
						"daemon",
						"[Daemon] PID file removed successfully"
					);
				},

				Err(e) => {
					dev_log!(
						"daemon",
						"error: [Daemon] Failed to remove PID file: {}",
						e
					);

					return Err(AirError::FileSystem(format!(
						"Failed to remove PID file: {}",
						e
					)));
				},
			}
		}

		// Try to clean up any temporary files
		let mut TempName = self.PIDFilePath.as_os_str().to_owned();

		TempName.push(".tmp");

		let TempDir = PathBuf::from(TempName);

		if TempDir.exists() {
			let _ = fs::remove_file(&TempDir);
		}

		dev_log!("daemon", "[Daemon] Daemon lock released");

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
