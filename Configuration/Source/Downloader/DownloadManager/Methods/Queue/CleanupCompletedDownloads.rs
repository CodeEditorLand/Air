//! # LibraryAir::Downloader::DownloadManager::Methods::Queue::CleanupCompletedDownloads: remove entries whose state is `Completed`, `Failed` or `Cancelled` from the tracking map

impl DownloaderDownloadManager {
	/// Remove entries whose state is `Completed`, `Failed` or `Cancelled`
	/// from the tracking map.
	pub async fn CleanupCompletedDownloads(&self) {
		let mut Stale: Vec<String> = Vec::new();

		let _ = self.ActiveDownloads.scan::<String, ()>(.., |Key, download| {
			if matches!(
				download.status,
				DownloadState::Completed
					| DownloadState::Failed
					| DownloadState::Cancelled
			) {
				Stale.push(Key.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let cleaned_count = Stale.len();

		for Key in Stale {
			self.ActiveDownloads.remove(&Key);
		}

		if cleaned_count > 0 {
			dev_log!(
				"update",
				"[DownloadManager] Cleaned up {} completed downloads",
				cleaned_count
			);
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
