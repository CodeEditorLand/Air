impl Struct {

	/// Remove entries whose state is `Completed`, `Failed` or `Cancelled`
	/// from the tracking map.
	pub async fn CleanupCompletedDownloads(&self) {
		let mut Stale:Vec<String> = Vec::new();

		let _ = self.ActiveDownloads.scan::<String, ()>(.., |Key, download| {
			if matches!(
				download.status,

				DownloadState::Completed
					| DownloadState::Failed
					| DownloadState::Cancelled
			) {
				Stale.push(Key.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let cleaned_count = Stale.len();

		for Key in Stale {
			self.ActiveDownloads.remove(&Key);
		}

		if cleaned_count > 0 {
			dev_log!(
				"update",

				"[DownloadManager] Cleaned up {} completed downloads",

				cleaned_count
			);
		}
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
