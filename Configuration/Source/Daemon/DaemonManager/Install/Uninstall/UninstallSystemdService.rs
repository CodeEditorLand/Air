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
	/// Run `systemctl stop` and `systemctl disable` (failures ignored), remove
	/// the unit file when present and run `systemctl daemon-reload`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn UninstallSystemdService(&self) -> Result<()> {
		let ServiceFilePath = format!(
			"/etc/systemd/system/{}.service",
			self.PlatformInfo.ServiceName
		);

		// Stop service first if running
		let _ = tokio::process::Command::new("systemctl")
			.args(["stop", &self.PlatformInfo.ServiceName])
			.output()
			.await;

		// Disable service
		let _ = tokio::process::Command::new("systemctl")
			.args(["disable", &self.PlatformInfo.ServiceName])
			.output()
			.await;

		// Remove service file
		if fs::remove_file(&ServiceFilePath).is_ok() {
			dev_log!("daemon", "[Daemon] Systemd service file removed");
		} else {
			dev_log!(
				"daemon",
				"warn: [Daemon] Service file {} not found",
				ServiceFilePath
			);
		}

		// Reload systemd
		let _ = tokio::process::Command::new("systemctl")
			.args(["daemon-reload"])
			.output()
			.await;

		dev_log!("daemon", "[Daemon] Systemd service uninstalled");

		Ok(())
	}
}
