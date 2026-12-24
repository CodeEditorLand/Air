impl Struct {
	/// Return `CurrentBytes` divided by whole seconds since `StartedAt`, or
	/// `0` when the entry has no start time or less than one second has
	/// passed.
	pub async fn CalculateDownloadRate(
		&self,

		DownloadID:&str,

		CurrentBytes:u64,
	) -> u64 {
		let mut Rate = 0u64;

		let _ = self.ActiveDownloads.read(DownloadID, |_, download| {
			match download.StartedAt {
				Some(StartedAt) => {
					let elapsed =
						chrono::Utc::now().signed_duration_since(StartedAt);

					let ElapsedSecs = elapsed.num_seconds() as u64;

					if ElapsedSecs > 0 {
						Rate = CurrentBytes / ElapsedSecs;
					}
				},

				None => {},
			}
		});

		Rate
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
