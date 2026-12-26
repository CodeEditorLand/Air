impl Struct {

	/// Build a winsvc-compatible XML service configuration for
	/// `ServiceName`. It is a file only: no service is registered with the
	/// Service Control Manager.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	#[cfg(target_os = "windows")]
	pub fn GenerateWindowsService(&self) -> Result<String> {
		// Generate winsvc-compatible XML configuration
		let ServiceContent = format!(
			include_str!("../../WindowsService.xml"),

			&self.PlatformInfo.ServiceName,

			"Air Daemon Service",

			"Background service for Land code editor",

			std::env::current_exe()
				.map(|p| p.display().to_string())
				.unwrap_or_else(|_| {
					"C:\\Program Files\\Air\\Air.exe".to_string()
				})
		);

		Ok(ServiceContent)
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

use crate::{
	AirError,
	Daemon::{
		DaemonManager::Struct,
		DaemonStatus::Struct as DaemonStatus,
		Platform::Enum as Platform,
		PlatformInfo::Struct as PlatformInfo,
	},
	Result,
	dev_log,
};
