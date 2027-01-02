//! # LibraryAir::Daemon::DaemonManager::New::Acquire::IsAlreadyRunning: report whether the PID file names a live Air process

impl DaemonDaemonManager {
	/// Report whether the PID file names a live Air process.
	///
	/// A missing file returns `Ok(false)`; a malformed file is logged, cleaned
	/// and returns `Ok(false)`; a PID that is not running is cleaned and
	/// returns `Ok(false)`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the PID file cannot be read, its
	/// PID does not parse, or stale-file cleanup fails.
	pub async fn IsAlreadyRunning(&self) -> Result<bool> {
		if !self.PIDFilePath.exists() {
			dev_log!("daemon", "[Daemon] PID file does not exist");

			return Ok(false);
		}

		// Read PID from file
		let PIDContent =
			fs::read_to_string(&self.PIDFilePath).map_err(|e| {
				AirError::FileSystem(format!("Failed to read PID file: {}", e))
			})?;

		// Parse PID content with checksum
		let parts: Vec<&str> = PIDContent.split('|').collect();

		if parts.len() < 2 {
			dev_log!(
				"daemon",
				"warn: [Daemon] Invalid PID file format, treating as stale"
			);

			self.CleanupStalePIDFile().await?;

			return Ok(false);
		}

		let pid: u32 = parts[0].trim().parse().map_err(|e| {
			dev_log!("daemon", "warn: [Daemon] Invalid PID in file: {}", e);

			AirError::FileSystem("Invalid PID file content".to_string())
		})?;

		// The stored checksum sits in parts[2] (after the timestamp in
		// parts[1]), so this branch never matches a file written by
		// AcquireLock. A mismatch would report running without deleting.
		if parts.len() >= 3 && parts[1].starts_with("CHECKSUM:") {
			// Remove "CHECKSUM:" prefix
			let StoredChecksum = &parts[1][9..];

			match *self.PIDChecksum.lock().await {
				Some(ref cksum) => {
					if cksum != StoredChecksum {
						dev_log!(
							"daemon",
							"warn: [Daemon] PID file checksum mismatch, file \
							 may be corrupted"
						); // Don't automatically delete - could be a different daemon instance

						return Ok(true);
					}
				},

				None => {},
			}
		}

		// Check if process exists with validation
		let IsRunning = Self::ValidateProcess(pid);

		if !IsRunning {
			// Clean up stale PID file with validation
			dev_log!(
				"daemon",
				"warn: [Daemon] Detected stale PID file for PID {}",
				pid
			);

			self.CleanupStalePIDFile().await?;
		}

		Ok(IsRunning)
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
