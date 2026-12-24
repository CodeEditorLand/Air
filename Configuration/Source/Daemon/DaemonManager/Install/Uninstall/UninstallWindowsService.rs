impl Struct {
	/// Remove the Windows service XML and log the `sc stop` and `sc delete`
	/// commands that would unregister it.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	#[cfg(target_os = "windows")]
	pub async fn UninstallWindowsService(&self) -> Result<()> {
		let ServiceFilePath = format!(
			"C:\\ProgramData\\Air\\{}.xml",
			self.PlatformInfo.ServiceName
		);

		// Remove the configuration file
		if fs::remove_file(&ServiceFilePath).is_ok() {
			dev_log!(
				"daemon",
				"[Daemon] Windows service configuration removed"
			);
		} else {
			dev_log!(
				"daemon",
				"warn: [Daemon] Service file {} not found",
				ServiceFilePath
			);
		}

		dev_log!("daemon", "[Daemon] To unregister the service, run:");

		dev_log!("daemon", "[Daemon]   sc stop AirDaemon");

		dev_log!("daemon", "[Daemon]   sc delete AirDaemon");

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
