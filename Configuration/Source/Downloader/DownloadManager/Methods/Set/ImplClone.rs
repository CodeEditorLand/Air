//! # LibraryAir::Downloader::DownloadManager::Methods::Set::ImplClone: `Clone` for `DownloadManager`

impl Clone for DownloaderDownloadManager {
	fn clone(&self) -> Self {
		Self {
			ActiveDownloads: self.ActiveDownloads.clone(),

			AppState: self.AppState.clone(),

			BackgroundTask: self.BackgroundTask.clone(),

			BandwidthLimiter: self.BandwidthLimiter.clone(),

			CacheDirectory: self.CacheDirectory.clone(),

			ChecksumVerifier: self.ChecksumVerifier.clone(),

			ConcurrentLimiter: self.ConcurrentLimiter.clone(),

			DownloadQueue: self.DownloadQueue.clone(),

			TokenBucket: self.TokenBucket.clone(),

			client: self.client.clone(),

			ClientTimeoutSecs: self.ClientTimeoutSecs.clone(),

			statistics: self.statistics.clone(),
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
