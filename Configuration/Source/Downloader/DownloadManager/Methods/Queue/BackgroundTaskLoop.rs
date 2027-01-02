//! # LibraryAir::Downloader::DownloadManager::Methods::Queue::BackgroundTaskLoop: every 60 s: process one queued download, remove finished entries from tracking and delete cache files older than seven days

impl DownloaderDownloadManager {
	/// Every 60 s: process one queued download, remove finished entries from
	/// tracking and delete cache files older than seven days.
	pub async fn BackgroundTaskLoop(&self) {
		let mut interval = tokio::time::interval(Duration::from_secs(60));

		loop {
			interval.tick().await;

			// Process queue
			match self.ProcessQueue().await {
				Err(e) => {
					dev_log!(
						"update",
						"error: [DownloadManager] Queue processing error: {}",
						e
					);
				},

				Ok(_) => {},
			}

			// Clean up completed downloads
			self.CleanupCompletedDownloads().await;

			// Clean up old cache files
			match self.CleanupCache().await {
				Err(e) => {
					dev_log!(
						"update",
						"error: [DownloadManager] Cache cleanup failed: {}",
						e
					);
				},

				Ok(_) => {},
			}
		}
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
