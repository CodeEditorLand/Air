//! # LibraryAir::Downloader::DownloadManager::Methods::New::DownloadFile: download `url` to `DestinationPath`, verifying against `checksum` when non-empty

impl DownloaderDownloadManager {
	/// Download `url` to `DestinationPath`, verifying against `checksum` when
	/// non-empty. Delegates to `DownloadFileWithConfig` with the live
	/// `Downloader.MaxRetries` and `Downloader.DownloadTimeoutSecs`.
	///
	/// # Errors
	///
	/// Propagates `DownloadFileWithConfig`'s error.
	pub async fn DownloadFile(
		&self,

		url: String,

		DestinationPath: String,

		checksum: String,
	) -> Result<DownloadResult> {
		let Live = self.AppState.GetConfiguration().await.Downloader.clone();

		self.DownloadFileWithConfig(DownloadConfig {
			checksum,
			destination: DestinationPath,
			MaxRetries: Live.MaxRetries,
			TimeoutSecs: Live.DownloadTimeoutSecs,
			url,
			..Default::default()
		})
		.await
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
