//! # LibraryAir::Downloader::DownloadManager::Methods::Validate::GetDiskSpaceWindows: return the free bytes available on the volume holding `path` through `GetDiskFreeSpaceExW`

impl DownloaderDownloadManager {
	/// Return the free bytes available on the volume holding `path` through
	/// `GetDiskFreeSpaceExW`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the Win32 call reports failure.
	#[cfg(windows)]
	pub fn GetDiskSpaceWindows(&self, path: &Path) -> Result<u64> {
		dev_log!(
			"update",
			"[DownloadManager] Checking disk space at: {}",
			path.display()
		);

		// Convert path to UTF-16 string
		let path_str: Vec<u16> =
			path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

		let mut free_bytes_available: u64 = 0;

		let mut total_bytes: u64 = 0;

		let mut total_free_bytes: u64 = 0;

		let result = unsafe {
			GetDiskFreeSpaceExW(
				windows::core::PCWSTR(path_str.as_ptr()),
				Some(&mut free_bytes_available as *mut u64),
				Some(&mut total_bytes as *mut u64),
				Some(&mut total_free_bytes as *mut u64),
			)
		};

		if let Err(error) = result {
			return Err(AirError::FileSystem(format!(
				"Failed to get disk space: {}",
				error
			)));
		}

		dev_log!(
			"update",
			"[DownloadManager] Disk space at {}: {} bytes available, {} bytes \
			 total",
			path.display(),
			free_bytes_available,
			total_bytes
		);

		use std::os::windows::ffi::OsStrExt;

		use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

		Ok(free_bytes_available)
	}
}

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
	time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};
use tokio::sync::{RwLock, Semaphore};

use crate::{
	AirError,
	ApplicationState::ApplicationState::ApplicationStateApplicationState as AppState,
	Configuration::ConfigurationManager,
	Downloader::{
		DownloadManager::DownloaderDownloadManager,
		RateLimit::DownloaderRateLimit as TokenBucket,
		Type::{
			DownloadConfig::DownloadConfiguration as DownloadConfig,
			DownloadPriority::TypeDownloadPriority as DownloadPriority,
			DownloadResult::TypeDownloadResult as DownloadResult,
			DownloadState::TypeDownloadState as DownloadState,
			DownloadStatistics::TypeDownloadStatistics as DownloadStatistics,
			DownloadStatus::TypeDownloadStatus as DownloadStatus,
			ProgressCallback::TypeProgressCallback as ProgressCallback,
			QueuedDownload::TypeQueuedDownload as QueuedDownload,
		},
	},
	Result,
	Utility,
	dev_log,
};
