impl Struct {
	/// Delete the PID file when its content starts with a digit. A read
	/// failure is logged and ignored.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file exists but cannot be
	/// removed.
	pub async fn CleanupStalePIDFile(&self) -> Result<()> {
		if !self.PIDFilePath.exists() {
			return Ok(());
		}

		// Verify the file is actually stale before deleting
		let content = fs::read_to_string(&self.PIDFilePath)
			.map_err(|e| {
				dev_log!(
					"daemon",
					"warn: [Daemon] Cannot verify stale PID file: {}",
					e
				);

				return false;
			})
			.ok();

		match content {
			Some(content) => {
				if content.starts_with(|c:char| c.is_numeric()) {
					// Clean up the stale PID file
					match fs::remove_file(&self.PIDFilePath) {
						Err(e) => {
							dev_log!(
								"daemon",
								"warn: [Daemon] Failed to remove stale PID \
								 file: {}",
								e
							);

							return Err(AirError::FileSystem(format!(
								"Failed to remove stale PID file: {}",
								e
							)));
						},

						Ok(_) => {},
					}

					dev_log!("daemon", "[Daemon] Cleaned up stale PID file");
				}
			},

			None => {},
		}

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
use sha2::{Digest, Sha256};
use crate::AirError;
use crate::Daemon::DaemonStatus::Struct as DaemonStatus;
use crate::Daemon::Platform::Enum as Platform;
use crate::Daemon::PlatformInfo::Struct as PlatformInfo;
use crate::Result;
use crate::dev_log;
use crate::Daemon::DaemonManager::Struct;
