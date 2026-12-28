impl Clone for Struct {

	fn clone(&self) -> Self {
		Self {
			ActiveDownloads:self.ActiveDownloads.clone(),

			AppState:self.AppState.clone(),

			BackgroundTask:self.BackgroundTask.clone(),

			BandwidthLimiter:self.BandwidthLimiter.clone(),

			CacheDirectory:self.CacheDirectory.clone(),

			ChecksumVerifier:self.ChecksumVerifier.clone(),

			ConcurrentLimiter:self.ConcurrentLimiter.clone(),

			DownloadQueue:self.DownloadQueue.clone(),

			TokenBucket:self.TokenBucket.clone(),

			client:self.client.clone(),

			ClientTimeoutSecs:self.ClientTimeoutSecs.clone(),

			statistics:self.statistics.clone(),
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
