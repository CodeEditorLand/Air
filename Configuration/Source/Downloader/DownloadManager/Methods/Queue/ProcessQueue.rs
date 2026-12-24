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
	/// Pop the front entry, decrement `QueuedDownloads` and spawn a task that
	/// runs `DownloadFileWithConfig` with the entry's URL, destination,
	/// checksum, priority and limits. Returns the queued id, or `None` when
	/// the queue is empty.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn ProcessQueue(&self) -> Result<Option<String>> {
		if !self.AppState.GetConfiguration().await.Downloader.Enabled {
			return Ok(None);
		}

		let mut queue = self.DownloadQueue.write().await;

		match queue.pop_front() {
			Some(queued) => {
				let download_id = queued.DownloadID.clone();

				drop(queue); // Release lock before starting download

				let Live =
					self.AppState.GetConfiguration().await.Downloader.clone();

				let config = DownloadConfig {
					MaxFileSize:queued.MaxFileSize,

					MaxRetries:Live.MaxRetries,

					ValidateDiskSpace:queued.ValidateDiskSpace,

					checksum:queued.checksum.clone(),

					destination:A!(queued.destination |> Lossy),

					priority:queued.priority,

					url:queued.url.clone(),

					TimeoutSecs:Live.DownloadTimeoutSecs,

					..Default::default()
				};

				{
					let mut stats = self.statistics.write().await;

					stats.QueuedDownloads =
						stats.QueuedDownloads.saturating_sub(1);
				}

				// Spawn download task in background
				let manager = self.clone();

				let download_id_clone = download_id.clone();

				tokio::spawn(async move {
					match manager.DownloadFileWithConfig(config).await {
						Err(e) => {
							dev_log!(
								"update",
								"error: [DownloadManager] Queued download \
								 failed [ID: {}]: {}",
								download_id_clone,
								e
							); // Update download status to failed

							let _ = manager
								.UpdateDownloadStatus(
									&download_id_clone,
									DownloadState::Failed,
									None,
									Some(e.to_string()),
								)
								.await;
						},

						Ok(_) => {},
					}
				});

				Ok(Some(download_id))
			},

			None => Ok(None),
		}
	}
}
