impl Struct {

	/// Set the global bandwidth limit to `mb_per_sec` clamped to
	/// `[1, 1000]`: the token bucket rate becomes that many bytes per second
	/// with a 5x burst, and `BandwidthLimiter` is replaced with one permit
	/// per MB/s. The log reports the unclamped value.
	pub async fn SetBandwidthLimit(&mut self, mb_per_sec:usize) {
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

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::{RwLock, Semaphore};

use crate::{
	AirError,
	ApplicationState::ApplicationState::Struct as AppState,
	Configuration::ConfigurationManager,
	Downloader::{
		DownloadManager::Struct,
		RateLimit::Struct as TokenBucket,
		Type::{
			DownloadConfig::Struct as DownloadConfig,
			DownloadPriority::Enum as DownloadPriority,
			DownloadResult::Struct as DownloadResult,
			DownloadState::Enum as DownloadState,
			DownloadStatistics::Struct as DownloadStatistics,
			DownloadStatus::Struct as DownloadStatus,
			ProgressCallback::Type as ProgressCallback,
			QueuedDownload::Struct as QueuedDownload,
		},
	},
	Result,
	Utility,
	dev_log,
};
