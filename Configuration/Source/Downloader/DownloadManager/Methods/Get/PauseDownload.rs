//! # LibraryAir::Downloader::DownloadManager::Methods::Get::PauseDownload: mark `DownloadID` `Paused`; the transfer loop then waits until it is resumed or cancelled

impl DownloaderDownloadManager {
	/// Mark `DownloadID` `Paused`; the transfer loop then waits until it is
	/// resumed or cancelled.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn PauseDownload(&self, DownloadID: &str) -> Result<()> {
		self.UpdateDownloadStatus(
			DownloadID,
			DownloadState::Paused,
			None,
			None,
		)
		.await?;

		dev_log!(
			"update",
			"[DownloadManager] Download paused [ID: {}]",
			DownloadID
		);

		Ok(())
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
