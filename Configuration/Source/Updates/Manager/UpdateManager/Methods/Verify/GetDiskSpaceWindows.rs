use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use md5;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::dev_log;
use crate::Updates::Lifecycle::DownloadSession::DownloadSession;
use crate::Updates::Lifecycle::InstallationStatus::Enum as InstallationStatus;
use crate::Updates::Contract::PackageFormat::PackageFormat;
use crate::Updates::Contract::PlatformConfig::PlatformConfig;
use crate::Updates::Contract::PlatformMetadata::Struct as PlatformMetadata;
use crate::Updates::Lifecycle::RollbackHistory::Struct as RollbackHistory;
use crate::Updates::Lifecycle::RollbackState::Struct as RollbackState;
use crate::Updates::Contract::UpdateChannel::Enum as UpdateChannel;
use crate::Updates::Contract::UpdateInfo::Struct as UpdateInfo;
use crate::Updates::Contract::UpdateStatus::Struct as UpdateStatus;
use crate::Updates::Contract::UpdateTelemetry::Struct as UpdateTelemetry;
use crate::Updates::Manager::UpdateManager::Struct;

impl Struct {
	/// Return the free bytes available on the volume holding `path` through
	/// `GetDiskFreeSpaceExW`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the Win32 call reports failure.
	#[cfg(target_os = "windows")]
	fn GetDiskSpaceWindows(&self, path:&Path) -> Result<u64> {
		use std::os::windows::ffi::OsStrExt;

		use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

		let PathWide:Vec<u16> =
			path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

		let mut FreeBytesAvailable:u64 = 0;

		let mut TotalBytes:u64 = 0;

		let mut TotalFreeBytes:u64 = 0;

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

		Ok(FreeBytesAvailable)
	}
}
