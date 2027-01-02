//! # LibraryAir::Downloader::DownloadManager::Methods::Validate::GetDiskStatvfs: call `statvfs` on `path` and return `(available_bytes, total_bytes)`

impl DownloaderDownloadManager {
	/// Call `statvfs` on `path` and return `(available_bytes, total_bytes)`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the path cannot be converted to a C
	/// string or `statvfs` fails.
	#[cfg(unix)]
	pub fn GetDiskStatvfs(&self, path: &Path) -> Result<(u64, u64)> {
		dev_log!(
			"update",
			"[DownloadManager] Checking disk space at: {}",
			path.display()
		);

		// Convert path to C string
		let path_cstr =
			CString::new(path.as_os_str().as_bytes()).map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to convert path to C string: {}",
					e
				))
			})?;

		// Call statvfs
		let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };

		let result = unsafe { libc::statvfs(path_cstr.as_ptr(), &mut stat) };

		if result != 0 {
			return Err(AirError::FileSystem(format!(
				"Failed to get disk stats: {}",
				std::io::Error::last_os_error()
			)));
		}

		// Calculate available and total space
		let fragment_size = stat.f_frsize as u64;

		let available_bytes = fragment_size * stat.f_bavail as u64;

		let total_bytes = fragment_size * stat.f_blocks as u64;

		dev_log!(
			"update",
			"[DownloadManager] Disk space at {}: {} bytes available, {} bytes \
			 total",
			path.display(),
			available_bytes,
			total_bytes
		);

		use std::{ffi::CString, os::unix::ffi::OsStrExt};

		Ok((available_bytes, total_bytes))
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
