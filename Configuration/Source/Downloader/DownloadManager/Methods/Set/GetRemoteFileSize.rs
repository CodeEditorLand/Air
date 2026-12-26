impl Struct {

	/// Issue a HEAD request for `url` (30 s timeout) and return the
	/// `Content-Length`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the request fails, the status is not
	/// successful, or `Content-Length` is absent.
	pub async fn GetRemoteFileSize(&self, url:&str) -> Result<u64> {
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
