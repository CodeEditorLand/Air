//! # LibraryAir::Downloader::DownloadManager::Methods::Calculate::UpdateDownloadStatus: update the tracked entry for `DownloadID`: set `status`, `progress` when given and `error`, and stamp `CompletedAt` for `Completed` or `Failed`

impl DownloaderDownloadManager {
	/// Update the tracked entry for `DownloadID`: set `status`, `progress`
	/// when given and `error`, and stamp `CompletedAt` for `Completed` or
	/// `Failed`. An unknown id is ignored.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn UpdateDownloadStatus(
		&self,

		DownloadID: &str,

		status: DownloadState,

		progress: Option<f32>,

		error: Option<String>,
	) -> Result<()> {
		self.ActiveDownloads.update(DownloadID, |_, download| {
			if status == DownloadState::Completed
				|| status == DownloadState::Failed
			{
				download.CompletedAt = Some(chrono::Utc::now());
			}

			download.status = status;

			match progress {
				Some(progress) => {
					download.progress = progress;
				},

				None => {},
			}

			download.error = error;
		});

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
