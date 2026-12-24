use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
	time::{Duration, Instant},
};
use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::{RwLock, Semaphore};
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct as AppState;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::Downloader::RateLimit::Struct as TokenBucket;
use crate::Downloader::Type::DownloadConfig::Struct as DownloadConfig;
use crate::Downloader::Type::DownloadPriority::Enum as DownloadPriority;
use crate::Downloader::Type::DownloadResult::Struct as DownloadResult;
use crate::Downloader::Type::DownloadState::Enum as DownloadState;
use crate::Downloader::Type::DownloadStatistics::Struct as DownloadStatistics;
use crate::Downloader::Type::DownloadStatus::Struct as DownloadStatus;
use crate::Downloader::Type::ProgressCallback::Type as ProgressCallback;
use crate::Downloader::Type::QueuedDownload::Struct as QueuedDownload;
use crate::Downloader::DownloadManager::Struct;

impl Struct {
	/// Check that the mount point holding `destination` has at least
	/// `RequiredBytes` free; a failed stat call is logged and treated as
	/// sufficient. On platforms other than Unix and Windows the check is
	/// logged as unavailable.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the current directory, mount point
	/// or destination path cannot be resolved, or when free space is below
	/// `RequiredBytes`.
	pub async fn ValidateDiskSpace(
		&self,

		url:&str,

		destination:&Path,

		RequiredBytes:u64,
	) -> Result<()> {
		// Get destination path
		let DestPath = if destination.is_absolute() {
			destination.to_path_buf()
		} else {
			std::env::current_dir()
				.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to get current directory: {}",
						e
					))
				})?
				.join(destination)
		};

		// Find the mount point
		let MountPoint = self.FindMountPoint(&DestPath)?;

		// Platform-specific free-space check follows.
		dev_log!(
			"update",
			"[DownloadManager] Validating disk space for URL {} (requires {} \
			 bytes) on mount point: {}",
			url,
			RequiredBytes,
			MountPoint.display()
		);

		#[cfg(unix)]
		{
			match self.GetDiskStatvfs(&MountPoint) {
				Ok((AvailableBytes, TotalBytes)) => {
					if AvailableBytes < RequiredBytes {
						dev_log!(
							"update",
							"warn: [DownloadManager] Insufficient disk space: \
							 {} bytes available, {} bytes required",
							AvailableBytes,
							RequiredBytes
						);

						return Err(AirError::FileSystem(format!(
							"Insufficient disk space: {} bytes available, {} \
							 bytes required",
							AvailableBytes, RequiredBytes
						)));
					}

					dev_log!(
						"update",
						"[DownloadManager] Sufficient disk space: {} bytes \
						 available, {} bytes required (total: {})",
						AvailableBytes,
						RequiredBytes,
						TotalBytes
					);
				},

				Err(e) => {
					dev_log!(
						"update",
						"warn: [DownloadManager] Failed to check disk space: \
						 {}, proceeding anyway",
						e
					);
				},
			}
		}

		#[cfg(windows)]
		{
			match self.GetDiskSpaceWindows(&MountPoint) {
				Ok(AvailableBytes) => {
					if AvailableBytes < RequiredBytes {
						dev_log!(
							"update",
							"warn: [DownloadManager] Insufficient disk space: \
							 {} bytes available, {} bytes required",
							AvailableBytes,
							RequiredBytes
						);

						return Err(AirError::FileSystem(format!(
							"Insufficient disk space: {} bytes available, {} \
							 bytes required",
							AvailableBytes, RequiredBytes
						)));
					}

					dev_log!(
						"update",
						"[DownloadManager] Sufficient disk space: {} bytes \
						 available, {} bytes required",
						AvailableBytes,
						RequiredBytes
					);
				},

				Err(e) => {
					dev_log!(
						"update",
						"warn: [DownloadManager] Failed to check disk space: \
						 {}, proceeding anyway",
						e
					);
				},
			}
		}

		#[cfg(not(any(unix, windows)))]
		{
			dev_log!(
				"update",
				"warn: [DownloadManager] Disk space validation not available \
				 on this platform"
			);
		}

		Ok(())
	}
}
