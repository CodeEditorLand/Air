//! # LibraryAir::Downloader::DownloadManager::Methods::Set::GetRemoteFileSize: issue a HEAD request for `url` (30 s timeout) and return the `Content-Length`

impl DownloaderDownloadManager {
	/// Issue a HEAD request for `url` (30 s timeout) and return the
	/// `Content-Length`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the request fails, the status is not
	/// successful, or `Content-Length` is absent.
	pub async fn GetRemoteFileSize(&self, url: &str) -> Result<u64> {
		let Client = self.CurrentClient().await?;

		let response = Client
			.head(url)
			.timeout(Duration::from_secs(30))
			.send()
			.await
			.map_err(|e| {
				AirError::Network(format!("Failed to get file size: {}", e))
			})?;

		A!(Guard(
			response.status().is_success(),
			AirError::Network(format!(
				"Failed to get file size: {}",
				response.status()
			))
		));

		response.content_length().ok_or_else(|| {
			AirError::Network("Content-Length header not found".to_string())
		})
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
