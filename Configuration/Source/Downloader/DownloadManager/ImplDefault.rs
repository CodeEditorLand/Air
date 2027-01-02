//! # LibraryAir::Downloader::DownloadManager::ImplDefault: `Default` for `DownloadStatistics`

impl Default for DownloadStatistics {
	fn default() -> Self {
		Self {
			ActiveDownloads: 0,

			AverageDownloadRate: 0.0,

			CancelledDownloads: 0,

			FailedDownloads: 0,

			PeakDownloadRate: 0,

			QueuedDownloads: 0,

			SuccessfulDownloads: 0,

			TotalBytesDownloaded: 0,

			TotalDownloadTimeSecs: 0.0,

			TotalDownloads: 0,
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
