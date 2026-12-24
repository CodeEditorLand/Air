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
