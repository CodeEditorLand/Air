//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify::GetDiskSpaceWindows: return the free bytes available on the volume holding `path` through `GetDiskFreeSpaceExW`

impl ManagerUpdateManager {
	/// Return the free bytes available on the volume holding `path` through
	/// `GetDiskFreeSpaceExW`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the Win32 call reports failure.
	#[cfg(target_os = "windows")]
	pub(crate) fn GetDiskSpaceWindows(&self, path: &Path) -> Result<u64> {
		let PathWide: Vec<u16> =
			path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

		let mut FreeBytesAvailable: u64 = 0;

		let mut TotalBytes: u64 = 0;

		let mut TotalFreeBytes: u64 = 0;

		let Result = unsafe {
			GetDiskFreeSpaceExW(
				windows::core::PCWSTR(PathWide.as_ptr()),
				Some(&mut FreeBytesAvailable as *mut u64),
				Some(&mut TotalBytes as *mut u64),
				Some(&mut TotalFreeBytes as *mut u64),
			)
		};

		if let Err(Error) = Result {
			return Err(AirError::FileSystem(format!(
				"Failed to read free disk space at {:?}: {}",
				path, Error
			)));
		}

		let _ = (TotalBytes, TotalFreeBytes);

		use std::os::windows::ffi::OsStrExt;

		use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

		Ok(FreeBytesAvailable)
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
