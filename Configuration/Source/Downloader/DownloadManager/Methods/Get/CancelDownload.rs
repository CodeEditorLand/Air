//! # LibraryAir::Downloader::DownloadManager::Methods::Get::CancelDownload: mark `DownloadID` `Cancelled`, remove its `.tmp` file when present, increment `CancelledDownloads` and decrement `ActiveDownloads`

impl DownloaderDownloadManager {
	/// Mark `DownloadID` `Cancelled`, remove its `.tmp` file when present,
	/// increment `CancelledDownloads` and decrement `ActiveDownloads`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn CancelDownload(&self, DownloadID: &str) -> Result<()> {
		dev_log!(
			"update",
			"[DownloadManager] Cancelling download [ID: {}]",
			DownloadID
		);

		self.UpdateDownloadStatus(
			DownloadID,
			DownloadState::Cancelled,
			None,
			None,
		)
		.await?;

		// Clean up temporary file if it exists
		match self.GetDownloadStatus(DownloadID).await {
			Some(status) => {
				let TempPath = status.destination.with_extension("tmp");

				if TempPath.exists() {
					let _ = tokio::fs::remove_file(&TempPath).await;
				}
			},

			None => {},
		}

		// Update statistics
		{
			let mut stats = self.statistics.write().await;

			stats.CancelledDownloads += 1;

			stats.ActiveDownloads = stats.ActiveDownloads.saturating_sub(1);
		}

		Ok(())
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
