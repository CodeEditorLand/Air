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
