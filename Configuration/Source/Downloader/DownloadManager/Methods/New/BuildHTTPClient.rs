impl Struct {

	/// Build a secured HTTP client with connection pooling and `TimeoutSecs`
	/// request timeout.
	pub fn BuildHTTPClient(TimeoutSecs:u64) -> Result<reqwest::Client> {
		crate::HTTP::SecuredClientBuilder::Fn(crate::HTTP::DNSPort::Fn())
			.map_err(|e| {
				AirError::Network(format!(
					"Failed to create HTTP client: {}",

					e
				))
			})?
			.timeout(Duration::from_secs(TimeoutSecs))
			.connect_timeout(Duration::from_secs(30))
			.pool_idle_timeout(Duration::from_secs(90))
			.pool_max_idle_per_host(10)
			.tcp_keepalive(Duration::from_secs(60))
			.user_agent("Land-AirDownloader/0.0.1")
			.build()
			.map_err(|e| {
				AirError::Network(format!("Failed to build HTTP client: {}", e))
			})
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
