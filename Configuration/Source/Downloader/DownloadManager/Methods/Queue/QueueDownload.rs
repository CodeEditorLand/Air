//! # LibraryAir::Downloader::DownloadManager::Methods::Queue::QueueDownload: append a `QueuedDownload` with a fresh id, sort the queue by descending priority then ascending `AddedAt`, increment `QueuedDownloads` and return the id

impl DownloaderDownloadManager {
	/// Append a `QueuedDownload` with a fresh id, sort the queue by
	/// descending priority then ascending `AddedAt`, increment
	/// `QueuedDownloads` and return the id.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when a non-empty destination cannot
	/// be expanded.
	pub async fn QueueDownload(
		&self,

		url: String,

		destination: String,

		checksum: String,

		priority: DownloadPriority,
	) -> Result<String> {
		if !self.AppState.GetConfiguration().await.Downloader.Enabled {
			return Err(AirError::Configuration(
				"Downloader is disabled in the live configuration".to_string(),
			));
		}

		let DownloadID = Utility::GenerateRequestID();

		let destination = if destination.is_empty() {
			self.CurrentCacheDirectory()
				.await?
				.join(url.split('/').last().unwrap_or("download.bin"))
		} else {
			ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
				&destination,
			)?
		};

		let queued_download = QueuedDownload {
			AddedAt: chrono::Utc::now(),

			DownloadID: DownloadID.clone(),

			MaxFileSize: None,

			ValidateDiskSpace: true,

			checksum,

			destination,

			priority,

			url,
		};

		let mut queue = self.DownloadQueue.write().await;

		queue.push_back(queued_download);

		// Sort by priority (higher priority first)
		queue.make_contiguous().sort_by(|a, b| {
			match b.priority.cmp(&a.priority) {
				std::cmp::Ordering::Equal => {
					// If same priority, use added_at (earlier first)
					a.AddedAt.cmp(&b.AddedAt)
				},
				order => order,
			}
		});

		{
			let mut stats = self.statistics.write().await;

			stats.QueuedDownloads += 1;
		}

		dev_log!(
			"update",
			"[DownloadManager] Download queued [ID: {}] with priority {:?}",
			DownloadID,
			priority
		);

		Ok(DownloadID)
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
