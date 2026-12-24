impl Struct {
	/// Insert a `Pending` status for `DownloadID`, stamp `StartedAt` and
	/// increment `ActiveDownloads`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn RegisterDownload(
		&self,

		DownloadID:&str,

		url:&str,

		destination:&PathBuf,

		ExpectedChecksum:Option<String>,
	) -> Result<()> {
		let mut stats = self.statistics.write().await;

		stats.ActiveDownloads += 1;

		drop(stats);

		let _ = self.ActiveDownloads.insert(
			DownloadID.to_string(),
			DownloadStatus {
				ActualChecksum:None,
				ChunksCompleted:0,
				CompletedAt:None,
				DownloadID:DownloadID.to_string(),
				DownloadRateBytesPerSec:0,
				ExpectedChecksum:ExpectedChecksum.clone(),
				StartedAt:Some(chrono::Utc::now()),
				TotalChunks:1,
				TotalSize:0,
				destination:destination.clone(),
				downloaded:0,
				error:None,
				progress:0.0,
				status:DownloadState::Pending,
				url:url.to_string(),
			},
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
