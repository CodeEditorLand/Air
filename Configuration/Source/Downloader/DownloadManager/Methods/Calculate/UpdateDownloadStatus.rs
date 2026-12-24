impl Struct {
	/// Update the tracked entry for `DownloadID`: set `status`, `progress`
	/// when given and `error`, and stamp `CompletedAt` for `Completed` or
	/// `Failed`. An unknown id is ignored.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn UpdateDownloadStatus(
		&self,

		DownloadID:&str,

		status:DownloadState,

		progress:Option<f32>,

		error:Option<String>,
	) -> Result<()> {
		self.ActiveDownloads.update(DownloadID, |_, download| {
			if status == DownloadState::Completed
				|| status == DownloadState::Failed
			{
				download.CompletedAt = Some(chrono::Utc::now());
			}

			download.status = status;

			match progress {
				Some(progress) => {
					download.progress = progress;
				},

				None => {},
			}

			download.error = error;
		});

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
