//! # LibraryAir::Downloader::DownloadManager::Methods::Calculate::CalculateChecksum: return the SHA-256 hex digest of `FilePath` through the checksum verifier

impl DownloaderDownloadManager {
	/// Return the SHA-256 hex digest of `FilePath` through the checksum
	/// verifier.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file does not exist or cannot
	/// be hashed.
	pub async fn CalculateChecksum(
		&self,

		FilePath: &PathBuf,
	) -> Result<String> {
		// Defensive: Validate input file exists
		let Missing = AirError::FileSystem(format!(
			"File not found for checksum calculation: {}",
			FilePath.display()
		));

		A!(Guard(FilePath.exists(), Missing));

		self.ChecksumVerifier.CalculateSHA256(FilePath).await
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
