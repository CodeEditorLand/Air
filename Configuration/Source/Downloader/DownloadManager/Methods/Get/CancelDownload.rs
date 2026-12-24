impl Struct {
	/// Mark `DownloadID` `Cancelled`, remove its `.tmp` file when present,
	/// increment `CancelledDownloads` and decrement `ActiveDownloads`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn CancelDownload(&self, DownloadID:&str) -> Result<()> {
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
