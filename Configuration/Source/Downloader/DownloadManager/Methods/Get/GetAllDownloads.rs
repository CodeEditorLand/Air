impl Struct {

	/// Clone every tracked download status, ordered by id.
	pub async fn GetAllDownloads(&self) -> Vec<DownloadStatus> {
		self.ActiveDownloads
			.range_cloned::<String, _>(..)
			.map(|(_, Download)| Download)
			.collect()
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
