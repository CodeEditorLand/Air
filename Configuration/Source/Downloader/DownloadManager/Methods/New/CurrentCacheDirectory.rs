//! # LibraryAir::Downloader::DownloadManager::Methods::New::CurrentCacheDirectory: return the live downloader cache directory, expanding the configured `Downloader.CacheDirectory` and creating it when missing

impl DownloaderDownloadManager {
	/// Return the live downloader cache directory, expanding the configured
	/// `Downloader.CacheDirectory` and creating it when missing.
	pub async fn CurrentCacheDirectory(&self) -> Result<PathBuf> {
		let config = self.AppState.GetConfiguration().await.Downloader.clone();

		let CacheDirectory =
			ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(&config.CacheDirectory)?;

		if !CacheDirectory.exists() {
			tokio::fs::create_dir_all(&CacheDirectory).await.map_err(|e| {
				AirError::Configuration(format!(
					"Failed to create cache directory: {}",
					e
				))
			})?;
		}

		Ok(CacheDirectory)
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
