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
	/// Run `launchctl unload -w` (failure ignored) and remove the plist when
	/// present.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn UninstallLaunchdService(&self) -> Result<()> {
		let ServiceFilePath = format!(
			"/Library/LaunchDaemons/{}.plist",
			self.PlatformInfo.ServiceName
		);

		// Unload service first
		let _ = tokio::process::Command::new("launchctl")
			.args(["unload", "-w", &ServiceFilePath])
			.output()
			.await;

		// Remove service file
		if fs::remove_file(&ServiceFilePath).is_ok() {
			dev_log!("daemon", "[Daemon] Launchd service file removed");
		} else {
			dev_log!(
				"daemon",
				"warn: [Daemon] Service file {} not found",
				ServiceFilePath
			);
		}

		dev_log!("daemon", "[Daemon] Launchd service uninstalled");

		Ok(())
	}
}
