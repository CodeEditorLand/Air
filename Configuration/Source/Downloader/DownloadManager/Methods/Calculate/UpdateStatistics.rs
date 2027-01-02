//! # LibraryAir::Downloader::DownloadManager::Methods::Calculate::UpdateStatistics: fold one finished download into the statistics: on success add bytes and time, update average and peak rates; on failure count a failure; increment `TotalDownloads` and decrement `ActiveDownloads`

impl DownloaderDownloadManager {
	/// Fold one finished download into the statistics: on success add bytes
	/// and time, recompute `AverageDownloadRate` and raise
	/// `PeakDownloadRate` when the rate is higher; on failure count a failed
	/// download. Increment `TotalDownloads` and decrement `ActiveDownloads`.
	pub async fn UpdateStatistics(
		&self,

		success: bool,

		bytes: u64,

		duration: Duration,
	) {
		let mut stats = self.statistics.write().await;

		if success {
			stats.SuccessfulDownloads += 1;

			stats.TotalBytesDownloaded += bytes;

			stats.TotalDownloadTimeSecs += duration.as_secs_f64();

			if stats.TotalDownloadTimeSecs > 0.0 {
				stats.AverageDownloadRate = stats.TotalBytesDownloaded as f64
					/ stats.TotalDownloadTimeSecs
			}

			// Update peak rate
			let CurrentRate = if duration.as_secs_f64() > 0.0 {
				(bytes as f64 / duration.as_secs_f64()) as u64
			} else {
				0
			};

			if CurrentRate > stats.PeakDownloadRate {
				stats.PeakDownloadRate = CurrentRate;
			}
		} else {
			stats.FailedDownloads += 1;
		}

		stats.TotalDownloads += 1;

		stats.ActiveDownloads = stats.ActiveDownloads.saturating_sub(1);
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
