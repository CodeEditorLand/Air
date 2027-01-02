//! # LibraryAir::Downloader::DownloadManager::Methods::Set::SetBandwidthLimit: set the global bandwidth limit to `mb_per_sec` clamped to `[1, 1000]`, replacing the token bucket and `BandwidthLimiter`

impl DownloaderDownloadManager {
	/// Set the global bandwidth limit to `mb_per_sec` clamped to
	/// `[1, 1000]`: the token bucket rate becomes that many bytes per second
	/// with a 5x burst, and `BandwidthLimiter` is replaced with one permit
	/// per MB/s. The log reports the unclamped value.
	pub async fn SetBandwidthLimit(&mut self, mb_per_sec: usize) {
		let bytes_per_sec = (mb_per_sec.max(1).min(1000) * 1024 * 1024) as u64;

		// Update token bucket refill rate
		{
			let mut bucket = self.TokenBucket.write().await;

			bucket.SetRate(bytes_per_sec);
		}

		// Also update semaphore for global limit (1 permit = 1MB)
		let permits = mb_per_sec.max(1).min(1000);

		self.BandwidthLimiter = Arc::new(Semaphore::new(permits));

		dev_log!(
			"update",
			"[DownloadManager] Bandwidth limit set to {} MB/s ({} bytes/s)",
			mb_per_sec,
			bytes_per_sec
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
