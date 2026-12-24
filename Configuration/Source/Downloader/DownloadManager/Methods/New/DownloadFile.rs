impl Struct {
	/// Download `url` to `DestinationPath`, verifying against `checksum` when
	/// non-empty. Delegates to `DownloadFileWithConfig` with the live
	/// `Downloader.MaxRetries` and `Downloader.DownloadTimeoutSecs`.
	///
	/// # Errors
	///
	/// Propagates `DownloadFileWithConfig`'s error.
	pub async fn DownloadFile(
		&self,

		url:String,

		DestinationPath:String,

		checksum:String,
	) -> Result<DownloadResult> {
		let Live = self.AppState.GetConfiguration().await.Downloader.clone();

		self.DownloadFileWithConfig(DownloadConfig {
			checksum,
			destination:DestinationPath,
			MaxRetries:Live.MaxRetries,
			TimeoutSecs:Live.DownloadTimeoutSecs,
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
