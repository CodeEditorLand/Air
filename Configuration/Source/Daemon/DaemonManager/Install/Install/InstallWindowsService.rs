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
	/// Write the Windows service XML to
	/// `C:\ProgramData\Air\<ServiceName>.xml` and log the `sc` commands that
	/// would register it. No service is registered.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the generated XML lacks
	/// `<service>`, and `FileSystem` when the directory, write or rename
	/// fails.
	#[cfg(target_os = "windows")]
	pub async fn InstallWindowsService(&self) -> Result<()> {
		let ServiceFileContent = self.GenerateWindowsService()?;

		let ServiceDir = "C:\\ProgramData\\Air";

		let ServiceFilePath =
			format!("{}\\{}.xml", ServiceDir, self.PlatformInfo.ServiceName);

		// Create directory if it doesn't exist
		fs::create_dir_all(&ServiceDir).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create service directory: {}",
				e
			))
		})?;

		// Create temporary file for atomic write
		let TempPath = format!("{}.tmp", ServiceFilePath);

		// Validate service content
		A!(Guard(
			ServiceFileContent.contains("<service>"),
			AirError::Configuration(
				"Generated service file is invalid".to_string()
			)
		));

		// Write to temporary file first
		fs::write(&TempPath, &ServiceFileContent).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to write temporary service file: {}",
				e
			))
		})?;

		// Atomic rename
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!(
				"Failed to rename service file: {}",
				e
			))
		})?;

		dev_log!(
			"daemon",
			"[Daemon] Windows service configuration written to {}",
			ServiceFilePath
		);

		dev_log!("daemon", "[Daemon] To register the service, run:");

		dev_log!(
			"daemon",
			"[Daemon]   sc create AirDaemon binPath= \"{}\" DisplayName= \
			 \"Air Daemon\"",
			std::env::current_exe()
				.unwrap_or_else(|_| "air.exe".into())
				.display()
		);

		dev_log!("daemon", "[Daemon]   sc config AirDaemon start= auto");

		dev_log!("daemon", "[Daemon]   sc start AirDaemon");

		Ok(())
	}
}
