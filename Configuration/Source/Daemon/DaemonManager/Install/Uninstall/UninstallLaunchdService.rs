//! # LibraryAir::Daemon::DaemonManager::Install::Uninstall::UninstallLaunchdService: run `launchctl unload -w` (failure ignored) and remove the plist when present

impl DaemonDaemonManager {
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
		let Specification = Hosted::Process::Specification::New("launchctl")
			.With_Arguments(["unload", "-w", ServiceFilePath.as_str()]);

		let _ = Hosted::Process::Run::Await(
			&Specification,
			&Hosted::Process::Cancellation::New(),
		)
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
