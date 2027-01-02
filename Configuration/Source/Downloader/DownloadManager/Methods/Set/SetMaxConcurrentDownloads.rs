//! # LibraryAir::Downloader::DownloadManager::Methods::Set::SetMaxConcurrentDownloads: replace `ConcurrentLimiter` with `max` permits clamped to `[1, 20]`

impl DownloaderDownloadManager {
	/// Replace `ConcurrentLimiter` with `max` permits clamped to `[1, 20]`.
	/// The log reports the unclamped value.
	pub async fn SetMaxConcurrentDownloads(&mut self, max: usize) {
		self.ConcurrentLimiter = Arc::new(Semaphore::new(max.max(1).min(20)));

		dev_log!(
			"update",
			"[DownloadManager] Max concurrent downloads set to {}",
			max
		);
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
