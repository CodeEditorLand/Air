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
	/// Delete files in the cache directory older than seven days, skipping
	/// any path that is the destination of a tracked download.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the directory or an entry cannot
	/// be read or its metadata or modification time is unavailable; a failed
	/// removal is logged.
	pub async fn CleanupCache(&self) -> Result<()> {
		let now = chrono::Utc::now();

		let CacheDirectory = self.CurrentCacheDirectory().await?;

		let mut entries =
			tokio::fs::read_dir(&CacheDirectory).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read cache directory: {}",
					e
				))
			})?;

		let mut cleaned_count = 0;

		while let Some(entry) = entries.next_entry().await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read cache entry: {}", e))
		})? {
			let metadata = entry.metadata().await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to get file metadata: {}",
					e
				))
			})?;

			if metadata.is_file() {
				let path = entry.path();

				// Skip if file is being actively used (check for active
				// downloads)
				let IsActive = {
					let mut Active = false;

					let _ =
						self.ActiveDownloads.scan::<String, ()>(.., |_, d| {
							if d.destination == path {
								Active = true;

								std::ops::ControlFlow::Break(())
							} else {
								std::ops::ControlFlow::Continue(())
							}
						});

					Active
				};

				if IsActive {
					continue;
				}

				let age = now.signed_duration_since(chrono::DateTime::<
					chrono::Utc,
				>::from(
					metadata.modified().map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to get modification time: {}",
							e
						))
					})?,
				));

				if age.num_days() > 7 {
					match tokio::fs::remove_file(&path).await {
						Ok(_) => {
							dev_log!(
								"update",
								"[DownloadManager] Removed old cache file: {}",
								entry.file_name().to_string_lossy()
							);

							cleaned_count += 1;
						},

						Err(e) => {
							dev_log!(
								"update",
								"warn: [DownloadManager] Failed to remove \
								 cache file {}: {}",
								entry.file_name().to_string_lossy(),
								e
							);
						},
					}
				}
			}
		}

		if cleaned_count > 0 {
			dev_log!(
				"update",
				"[DownloadManager] Cleaned up {} old cache files",
				cleaned_count
			);
		}

		Ok(())
	}
}
