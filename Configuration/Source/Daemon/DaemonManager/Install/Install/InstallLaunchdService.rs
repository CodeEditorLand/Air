//! # LibraryAir::Daemon::DaemonManager::Install::Install::InstallLaunchdService: write the launchd plist through a `.tmp` sibling and set mode `0o644`; it is not loaded

impl DaemonDaemonManager {
	/// Write the launchd plist through a `.tmp` sibling and set mode `0o644`;
	/// it is not loaded.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the generated plist lacks the
	/// XML and DOCTYPE headers, and `FileSystem` when writing or renaming
	/// fails.
	pub async fn InstallLaunchdService(&self) -> Result<()> {
		let ServiceFileContent = self.GenerateLaunchdService()?;

		let ServiceFilePath = format!(
			"/Library/LaunchDaemons/{}.plist",
			self.PlatformInfo.ServiceName
		);

		// Create temporary file for atomic write
		let TempPath = format!("{}.tmp", ServiceFilePath);

		// Validate plist content
		if !ServiceFileContent.contains("<?xml")
			|| !ServiceFileContent.contains("<!DOCTYPE plist")
		{
			return Err(AirError::Configuration(
				"Generated plist file is invalid".to_string(),
			));
		}

		// Write to temporary file first
		fs::write(&TempPath, &ServiceFileContent).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to write temporary plist file: {}",
				e
			))
		})?;

		// Atomic rename
		#[cfg(unix)]
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!("Failed to rename plist file: {}", e))
		})?;

		#[cfg(not(unix))]
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!("Failed to rename plist file: {}", e))
		})?;

		// Set proper permissions
		#[cfg(unix)]
		{
			fs::set_permissions(
				&ServiceFilePath,
				fs::Permissions::from_mode(0o644),
			)
			.map_err(|e| {
				dev_log!(
					"daemon",
					"error: [Daemon] Failed to set plist file \
						 permissions: {}",
					e
				);
			})
			.ok();

			use std::os::unix::fs::PermissionsExt;
		}

		dev_log!(
			"daemon",
			"[Daemon] Launchd service installed at {}",
			ServiceFilePath
		);

		// No need to load immediately - launchd will pick it up automatically
		// User can run: sudo launchctl load -w
		// /Library/LaunchDaemons/Air-daemon.plist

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
