impl Struct {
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

		url:String,

		destination:String,

		checksum:String,

		priority:DownloadPriority,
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
			ConfigurationManager::Struct::ExpandPath(&destination)?
		};

		let queued_download = QueuedDownload {
			AddedAt:chrono::Utc::now(),

			DownloadID:DownloadID.clone(),

			MaxFileSize:None,

			ValidateDiskSpace:true,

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
