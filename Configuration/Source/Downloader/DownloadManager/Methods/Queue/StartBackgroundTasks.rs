impl Struct {
	/// Spawn `BackgroundTaskLoop` and return its handle.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn StartBackgroundTasks(
		&self,
	) -> Result<tokio::task::JoinHandle<()>> {
		let manager = self.clone();

		let handle = Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::Enum::Background, async move {
			manager.BackgroundTaskLoop().await;
		}).expect("Hosted::Execution spawn requires a Tokio runtime");

		*self.BackgroundTask.write().await = Some(handle.abort_handle());

		dev_log!("update", "[DownloadManager] Background tasks started");

		Ok(handle)
	}
}

use std::{collections::VecDeque, path::{Path, PathBuf}, sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	}, time::{Duration, Instant}};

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
