//! # LibraryAir::Downloader::DownloadManager::Methods::Set::ReassembleChunks: create `destination`, append each chunk's file in ascending `start` order and flush

impl DownloaderDownloadManager {
	/// Create `destination`, append each chunk's file in ascending `start`
	/// order and flush.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the destination cannot be created,
	/// a chunk file cannot be read, or a write or flush fails.
	pub async fn ReassembleChunks(
		&self,

		chunks: &[ChunkInfo],

		destination: &Path,
	) -> Result<()> {
		let mut file =
			tokio::fs::File::create(destination).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create destination file: {}",
					e
				))
			})?;

		// Sort chunks by start position
		let mut sorted_chunks: Vec<_> = chunks.iter().collect();

		sorted_chunks.sort_by_key(|c| c.start);

		for chunk in sorted_chunks {
			file.write_all(&tokio::fs::read(&chunk.temp_path).await.map_err(
				|e| {
					AirError::FileSystem(format!("Failed to read chunk: {}", e))
				},
			)?)
			.await
			.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to write chunk to file: {}",
					e
				))
			})?;

			dev_log!(
				"update",
				"[DownloadManager] Reassembled chunk (bytes {}-{})",
				chunk.start,
				chunk.end
			);
		}

		file.flush().await.map_err(|e| {
			AirError::FileSystem(format!("Failed to flush file: {}", e))
		})?;

		dev_log!(
			"update",
			"[DownloadManager] All chunks reassembled successfully"
		);

		use tokio::io::AsyncWriteExt;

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
		DownloadManager::{
			ChunkInfo::DownloadManagerChunkInfo as ChunkInfo,
			DownloaderDownloadManager,
		},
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
