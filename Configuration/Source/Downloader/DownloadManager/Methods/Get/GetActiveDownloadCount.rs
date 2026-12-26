impl Struct {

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
