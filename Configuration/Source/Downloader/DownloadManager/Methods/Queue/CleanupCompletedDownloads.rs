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
