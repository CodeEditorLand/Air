//! # LibraryAir::Downloader::DownloadManager::Methods::Set::DownloadChunk: fetch `chunk.start..=chunk.end` with a `Range` header (300 s timeout), require `206 Partial Content`, and write the bytes to `chunk.temp_path`

impl DownloaderDownloadManager {
	/// Fetch `chunk.start..=chunk.end` with a `Range` header (300 s timeout),
	/// require `206 Partial Content`, and write the bytes to
	/// `chunk.temp_path`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the request fails, the status is not
	/// `206`, the body length differs from the requested range or the body
	/// cannot be read, and `FileSystem` when the chunk file cannot be written.
	pub async fn DownloadChunk(
		&self,

		url: &str,

		chunk: &ChunkInfo,

		chunk_index: usize,
	) -> Result<()> {
		dev_log!(
			"update",
			"[DownloadManager] Downloading chunk {} (bytes {}-{})",
			chunk_index,
			chunk.start,
			chunk.end
		);

		let Client = self.CurrentClient().await?;

		let response = Client
			.get(url)
			.header(
				reqwest::header::RANGE,
				format!("bytes={}-{}", chunk.start, chunk.end),
			)
			.timeout(Duration::from_secs(300))
			.send()
			.await
			.map_err(|e| {
				AirError::Network(format!(
					"Failed to start chunk download: {}",
					e
				))
			})?;

		if response.status() != reqwest::StatusCode::PARTIAL_CONTENT {
			return Err(AirError::Network(format!(
				"Chunk download failed with status: {}",
				response.status()
			)));
		}

		// Save chunk to temporary file
		let bytes = response.bytes().await.map_err(|e| {
			AirError::Network(format!("Failed to read chunk bytes: {}", e))
		})?;

		let ExpectedLength = chunk.end - chunk.start + 1;

		if bytes.len() as u64 != ExpectedLength {
			return Err(AirError::Network(format!(
				"Chunk {} size mismatch: expected {} bytes, got {}",
				chunk_index,
				ExpectedLength,
				bytes.len()
			)));
		}

		tokio::fs::write(&chunk.temp_path, &bytes).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to write chunk: {}", e))
		})?;

		dev_log!(
			"update",
			"[DownloadManager] Chunk {} downloaded: {} bytes",
			chunk_index,
			bytes.len()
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
