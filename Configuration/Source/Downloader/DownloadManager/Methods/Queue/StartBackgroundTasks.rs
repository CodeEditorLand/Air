//! # LibraryAir::Downloader::DownloadManager::Methods::Queue::StartBackgroundTasks: spawn `BackgroundTaskLoop` and return its handle

impl DownloaderDownloadManager {
	/// Spawn `BackgroundTaskLoop` and return its handle.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn StartBackgroundTasks(
		&self,
	) -> Result<tokio::task::JoinHandle<()>> {
		let manager = self.clone();

		let handle = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				manager.BackgroundTaskLoop().await;
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		*self.BackgroundTask.write().await = Some(handle.abort_handle());

		dev_log!("update", "[DownloadManager] Background tasks started");

		Ok(handle)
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
