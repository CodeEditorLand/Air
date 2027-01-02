//! # LibraryAir::Downloader::DownloadManager::Methods::Queue::ProcessQueue: pop the front entry, decrement `QueuedDownloads` and spawn a task that runs `DownloadFileWithConfig` with the entry's URL, destination, checksum, priority and limits

impl DownloaderDownloadManager {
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
					MaxFileSize: queued.MaxFileSize,

					MaxRetries: Live.MaxRetries,

					ValidateDiskSpace: queued.ValidateDiskSpace,

					checksum: queued.checksum.clone(),

					destination: A!(queued.destination |> Lossy),

					priority: queued.priority,

					url: queued.url.clone(),

					TimeoutSecs: Live.DownloadTimeoutSecs,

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

				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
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
					},
				)
				.expect("Hosted::Execution spawn requires a Tokio runtime");

				Ok(Some(download_id))
			},

			None => Ok(None),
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
