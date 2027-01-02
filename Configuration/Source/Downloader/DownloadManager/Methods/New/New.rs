//! # LibraryAir::Downloader::DownloadManager::Methods::New::New: create a manager for `AppState`: expand and create the cache directory, build the secured HTTP client and install the default token bucket and concurrency limiter

impl DownloaderDownloadManager {
	/// Create a manager for `AppState`: expand and create the cache
	/// directory, build a secured HTTP client with the configured timeout,
	/// and install the default token bucket (100 MB/s, 5x burst) and
	/// concurrency limiter (5 permits). Marks the `downloader` service
	/// `Running`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the cache path is empty or the
	/// directory cannot be created, `Network` when the HTTP client cannot be
	/// built, and `Internal` when the service status update fails.
	pub async fn new(AppState: Arc<AppState>) -> Result<Self> {
		let config = AppState.GetConfiguration().await.Downloader.clone();

		// Expand and validate cache directory path
		let CacheDirectory =
			ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(&config.CacheDirectory)?;

		// Clone CacheDirectory before moving
		let CacheDirectoryClone = CacheDirectory.clone();

		// Clone for struct init (PascalCase field name)
		let CacheDirectoryCloneForInit = CacheDirectoryClone.clone();

		// Create cache directory if it doesn't exist
		tokio::fs::create_dir_all(&CacheDirectory).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to create cache directory: {}",
				e
			))
		})?;

		// Create HTTP client with connection pooling and timeouts
		let client = Self::BuildHTTPClient(config.DownloadTimeoutSecs)?;

		// Global limit semaphore: not acquired by the transfer path, only
		// replaced by SetBandwidthLimit.
		let BandwidthLimiter = Arc::new(Semaphore::new(100));

		// Token bucket for precise bandwidth throttling (default: 100 MB/s)
		let TokenBucket =
			Arc::new(RwLock::new(TokenBucket::new(100 * 1024 * 1024, 5.0)));

		// Concurrent download limiter (max 5 parallel downloads)
		let ConcurrentLimiter = Arc::new(Semaphore::new(5));

		let manager = Self {
			ActiveDownloads:Arc::new(BBTreeMap::new()),

			AppState,

			BackgroundTask:Arc::new(RwLock::new(None)),

			BandwidthLimiter,

			CacheDirectory:CacheDirectoryCloneForInit,

			ChecksumVerifier:Arc::new(
				crate::Security::ChecksumVerifier::SecurityChecksumVerifier::New(),
			),

			ConcurrentLimiter,

			DownloadQueue:Arc::new(RwLock::new(VecDeque::new())),

			TokenBucket,

			client:Arc::new(RwLock::new(client)),

			ClientTimeoutSecs:Arc::new(AtomicU64::new(
				config.DownloadTimeoutSecs,
			)),

			statistics:Arc::new(RwLock::new(DownloadStatistics::default())),
		};

		// Initialize service status
		manager
			.AppState
			.UpdateServiceStatus(
				"downloader",

				crate::ApplicationState::ServiceStatus::ApplicationStateServiceStatus::Running,
			)
			.await
			.map_err(|e| AirError::Internal(e.to_string()))?;

		dev_log!(
			"update",
			"[DownloadManager] Initialized with cache directory: {}",
			CacheDirectory.display()
		);

		Ok(manager)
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
