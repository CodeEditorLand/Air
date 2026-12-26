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
