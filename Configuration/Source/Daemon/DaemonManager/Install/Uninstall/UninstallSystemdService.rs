//! # LibraryAir::Daemon::DaemonManager::Install::Uninstall::UninstallSystemdService: run `systemctl stop` and `systemctl disable` (failures ignored), remove the unit file when present and run `systemctl daemon-reload`

impl DaemonDaemonManager {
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
		let Stop = Hosted::Process::Specification::New("systemctl")
			.With_Arguments(["stop", self.PlatformInfo.ServiceName.as_str()]);

		let _ = Hosted::Process::Run::Await(
			&Stop,
			&Hosted::Process::Cancellation::New(),
		)
		.await;

		// Disable service
		let Disable = Hosted::Process::Specification::New("systemctl")
			.With_Arguments([
				"disable",
				self.PlatformInfo.ServiceName.as_str(),
			]);

		let _ = Hosted::Process::Run::Await(
			&Disable,
			&Hosted::Process::Cancellation::New(),
		)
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
		let Reload = Hosted::Process::Specification::New("systemctl")
			.With_Arguments(["daemon-reload"]);

		let _ = Hosted::Process::Run::Await(
			&Reload,
			&Hosted::Process::Cancellation::New(),
		)
		.await;

		dev_log!("daemon", "[Daemon] Systemd service uninstalled");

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
