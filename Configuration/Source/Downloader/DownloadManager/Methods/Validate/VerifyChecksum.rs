//! # LibraryAir::Downloader::DownloadManager::Methods::Validate::VerifyChecksum: compare the SHA-256 of `FilePath` with `ExpectedChecksum`, ignoring case and a leading `sha256:` on the expected value

impl DownloaderDownloadManager {
	/// Compare the SHA-256 of `FilePath` with `ExpectedChecksum`, ignoring
	/// case and a leading `sha256:` on the expected value.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file does not exist or cannot
	/// be hashed, and `AirError::Network` on a mismatch.
	pub async fn VerifyChecksum(
		&self,

		FilePath: &PathBuf,

		ExpectedChecksum: &str,
	) -> Result<()> {
		// Defensive: Validate input file exists
		let Missing = AirError::FileSystem(format!(
			"File not found for checksum verification: {}",
			FilePath.display()
		));

		A!(Guard(FilePath.exists(), Missing));

		let ActualChecksum =
			self.ChecksumVerifier.CalculateSHA256(FilePath).await?;

		// Normalize checksums (handle case-insensitivity, remove prefix, etc.)
		let NormalizedExpected =
			ExpectedChecksum.trim().to_lowercase().replace("sha256:", "");

		let NormalizedActual = ActualChecksum.trim().to_lowercase();

		if NormalizedActual != NormalizedExpected {
			dev_log!(
				"update",
				"error: [DownloadManager] Checksum mismatch for {}: expected \
				 {}, got {}",
				FilePath.display(),
				NormalizedExpected,
				NormalizedActual
			);

			return Err(AirError::Network(format!(
				"Checksum verification failed: expected {}, got {}",
				NormalizedExpected, NormalizedActual
			)));
		}

		dev_log!(
			"update",
			"[DownloadManager] Checksum verified for file: {}",
			FilePath.display()
		);

		Ok(())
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
