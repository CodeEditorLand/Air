impl Struct {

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
