//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify::ValidateDiskSpace: validate free disk space against `<required_bytes>` on Windows (`GetDiskFreeSpaceExW`) and Unix (`statvfs`)

impl ManagerUpdateManager {
	/// Validate free disk space against `<required_bytes>` on Windows
	/// (`GetDiskFreeSpaceExW`) and Unix (`statvfs`).
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when cache metadata cannot be read or the
	/// platform free-space probe fails, and `AirError::Configuration` when free
	/// space is below `<required_bytes>`.
	pub(crate) async fn ValidateDiskSpace(
		&self,

		required_bytes: u64,
	) -> Result<()> {
		// Get disk space information
		let CacheDirectory = self.LiveCacheDirectory().await?;

		let metadata =
			tokio::fs::metadata(&CacheDirectory).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to get cache directory info: {}",
					e
				))
			})?;

		let _ = &metadata;

		#[cfg(target_os = "windows")]
		let free_space = self.GetDiskSpaceWindows(&CacheDirectory)?;

		#[cfg(not(target_os = "windows"))]
		let free_space = {
			let _device_id = metadata.dev();

			// Get free space on Unix-like systems using statvfs. The path
			// must be a NUL-terminated C string: a Rust string's buffer has
			// no terminator, so passing its pointer directly read past the
			// end of the allocation. Use the OS string bytes so a non-UTF-8
			// cache directory is not lossily rewritten.
			let CacheCString = CString::new(
				CacheDirectory.as_os_str().as_bytes(),
			)
			.map_err(|Error| {
				AirError::FileSystem(format!(
					"Failed to convert cache path for statvfs: {}",
					Error
				))
			})?;

			let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };

			let result =
				unsafe { libc::statvfs(CacheCString.as_ptr(), &mut stat) };

			if result != 0 {
				return Err(AirError::FileSystem(format!(
					"Failed to read free disk space at {:?}: {}",
					CacheDirectory,
					std::io::Error::last_os_error()
				)));
			}

			use std::{
				ffi::CString,
				os::unix::{ffi::OsStrExt, fs::MetadataExt},
			};

			stat.f_bavail as u64 * stat.f_bsize as u64
		};

		if free_space < required_bytes {
			return Err(AirError::Configuration(format!(
				"Insufficient disk space: required {} bytes, available {} bytes",
				required_bytes, free_space
			)));
		}

		dev_log!(
			"update",
			"[UpdateManager] Disk space check passed: {} bytes available, {} \
			 bytes required",
			free_space,
			required_bytes
		);

		Ok(())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use md5;

use crate::{
	AirError,
	Configuration::ConfigurationManager,
	Result,
	Updates::{
		Contract::{
			PackageFormat::PackageFormat,
			PlatformConfiguration::PlatformConfiguration,
			PlatformMetadata::ContractPlatformMetadata as PlatformMetadata,
			UpdateChannel::ContractUpdateChannel as UpdateChannel,
			UpdateInfo::ContractUpdateInfoRow as UpdateInfo,
			UpdateStatus::ContractUpdateStatus as UpdateStatus,
			UpdateTelemetry::ContractUpdateTelemetry as UpdateTelemetry,
		},
		Lifecycle::{
			DownloadSession::DownloadSession,
			InstallationStatus::LifecycleInstallationStatus as InstallationStatus,
			RollbackHistory::LifecycleRollbackHistory as RollbackHistory,
			RollbackState::LifecycleRollbackState as RollbackState,
		},
		Manager::UpdateManager::ManagerUpdateManager,
	},
	dev_log,
};
