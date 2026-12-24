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
	/// Write the systemd unit through a `.tmp` sibling, set mode `0o644` and
	/// run `systemctl daemon-reload`. The reload result is ignored.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the generated unit lacks
	/// `[Unit]` or `[Service]`, and `FileSystem` when writing or renaming
	/// fails.
	pub async fn InstallSystemdService(&self) -> Result<()> {
		let ServiceFileContent = self.GenerateSystemdService()?;

		let ServiceFilePath = format!(
			"/etc/systemd/system/{}.service",
			self.PlatformInfo.ServiceName
		);

		// Create temporary file for atomic write
		let TempPath = format!("{}.tmp", ServiceFilePath);

		// Validate service content
		if !ServiceFileContent.contains("[Unit]")
			|| !ServiceFileContent.contains("[Service]")
		{
			return Err(AirError::Configuration(
				"Generated service file is invalid".to_string(),
			));
		}

		// Write to temporary file first
		fs::write(&TempPath, &ServiceFileContent).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to write temporary service file: {}",
				e
			))
		})?;

		// Atomic rename
		#[cfg(unix)]
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!(
				"Failed to rename service file: {}",
				e
			))
		})?;

		#[cfg(not(unix))]
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!(
				"Failed to rename service file: {}",
				e
			))
		})?;

		// Set proper permissions
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;

			fs::set_permissions(
				&ServiceFilePath,
				fs::Permissions::from_mode(0o644),
			)
			.map_err(|e| {
				dev_log!(
					"daemon",
					"error: [Daemon] Failed to set service file \
						 permissions: {}",
					e
				);
			})
			.ok();
		}

		dev_log!(
			"daemon",
			"[Daemon] Systemd service installed at {}",
			ServiceFilePath
		);

		// Run daemon-reload to notify systemd
		let _ = tokio::process::Command::new("systemctl")
			.args(["daemon-reload"])
			.output()
			.await;

		Ok(())
	}
}
