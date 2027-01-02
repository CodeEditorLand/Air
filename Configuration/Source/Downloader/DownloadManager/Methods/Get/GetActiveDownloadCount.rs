//! # LibraryAir::Downloader::DownloadManager::Methods::Get::GetActiveDownloadCount: count tracked entries whose state is `Downloading`, `Verifying` or `Resuming`

impl DownloaderDownloadManager {
	/// Count tracked entries whose state is `Downloading`, `Verifying` or
	/// `Resuming`.
	pub async fn GetActiveDownloadCount(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveDownloads.scan::<String, ()>(.., |_, s| {
			if matches!(
				s.status,
				DownloadState::Downloading
					| DownloadState::Verifying
					| DownloadState::Resuming
			) {
				Count += 1;
			}

			std::ops::ControlFlow::Continue(())
		});

		Count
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

use serde::{Deserialize, Serialize};
use tokio::sync::{RwLock, Semaphore};

use crate::{
	AirError,
	ApplicationState::ApplicationState::ApplicationStateApplicationState as AppState,
	Configuration::ConfigurationManager,
	Downloader::{
		DownloadManager::DownloaderDownloadManager,
		RateLimit::DownloaderRateLimit as TokenBucket,
		Type::{
			DownloadConfig::DownloadConfiguration as DownloadConfig,
			DownloadPriority::TypeDownloadPriority as DownloadPriority,
			DownloadResult::TypeDownloadResult as DownloadResult,
			DownloadState::TypeDownloadState as DownloadState,
			DownloadStatistics::TypeDownloadStatistics as DownloadStatistics,
			DownloadStatus::TypeDownloadStatus as DownloadStatus,
			ProgressCallback::TypeProgressCallback as ProgressCallback,
			QueuedDownload::TypeQueuedDownload as QueuedDownload,
		},
	},
	Result,
	Utility,
	dev_log,
};
