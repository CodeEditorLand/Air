//! # LibraryAir::Downloader::DownloadManager::Methods::New::CurrentClient: return an HTTP client for the live `Downloader.DownloadTimeoutSecs`, rebuilding the cached client when the configured timeout changed

impl DownloaderDownloadManager {
	/// Return an HTTP client for the live `Downloader.DownloadTimeoutSecs`,
	/// rebuilding the cached client when the configured timeout changed.
	pub async fn CurrentClient(&self) -> Result<reqwest::Client> {
		let TimeoutSecs = self
			.AppState
			.GetConfiguration()
			.await
			.Downloader
			.DownloadTimeoutSecs;

		if self.ClientTimeoutSecs.load(Ordering::Acquire) == TimeoutSecs {
			return Ok(self.client.read().await.clone());
		}

		let NewClient = Self::BuildHTTPClient(TimeoutSecs)?;

		*self.client.write().await = NewClient.clone();

		self.ClientTimeoutSecs.store(TimeoutSecs, Ordering::Release);

		Ok(NewClient)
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
