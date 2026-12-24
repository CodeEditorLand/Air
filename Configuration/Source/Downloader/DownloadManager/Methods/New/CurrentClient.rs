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
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct as AppState;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::Downloader::RateLimit::Struct as TokenBucket;
use crate::Downloader::Type::DownloadConfig::Struct as DownloadConfig;
use crate::Downloader::Type::DownloadPriority::Enum as DownloadPriority;
use crate::Downloader::Type::DownloadResult::Struct as DownloadResult;
use crate::Downloader::Type::DownloadState::Enum as DownloadState;
use crate::Downloader::Type::DownloadStatistics::Struct as DownloadStatistics;
use crate::Downloader::Type::DownloadStatus::Struct as DownloadStatus;
use crate::Downloader::Type::ProgressCallback::Type as ProgressCallback;
use crate::Downloader::Type::QueuedDownload::Struct as QueuedDownload;
use crate::Downloader::DownloadManager::Struct;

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

		let NewClient = Self::BuildHttpClient(TimeoutSecs)?;

		*self.client.write().await = NewClient.clone();

		self.ClientTimeoutSecs.store(TimeoutSecs, Ordering::Release);

		Ok(NewClient)
	}
}
