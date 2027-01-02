//! # LibraryAir::Downloader::DownloadManager::Methods::Calculate::RegisterDownload: insert a `Pending` status for `DownloadID`, stamp `StartedAt` and increment `ActiveDownloads`

impl DownloaderDownloadManager {
	/// Insert a `Pending` status for `DownloadID`, stamp `StartedAt` and
	/// increment `ActiveDownloads`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn RegisterDownload(
		&self,

		DownloadID: &str,

		url: &str,

		destination: &PathBuf,

		ExpectedChecksum: Option<String>,
	) -> Result<()> {
		let mut stats = self.statistics.write().await;

		stats.ActiveDownloads += 1;

		drop(stats);

		let _ = self.ActiveDownloads.insert(
			DownloadID.to_string(),
			DownloadStatus {
				ActualChecksum: None,
				ChunksCompleted: 0,
				CompletedAt: None,
				DownloadID: DownloadID.to_string(),
				DownloadRateBytesPerSec: 0,
				ExpectedChecksum: ExpectedChecksum.clone(),
				StartedAt: Some(chrono::Utc::now()),
				TotalChunks: 1,
				TotalSize: 0,
				destination: destination.clone(),
				downloaded: 0,
				error: None,
				progress: 0.0,
				status: DownloadState::Pending,
				url: url.to_string(),
			},
		);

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
