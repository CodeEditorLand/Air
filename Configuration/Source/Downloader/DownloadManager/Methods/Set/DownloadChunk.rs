impl Struct {
	/// Fetch `chunk.start..=chunk.end` with a `Range` header (300 s timeout),
	/// require `206 Partial Content`, and write the bytes to
	/// `chunk.temp_path`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the request fails, the status is not
	/// `206` or the body cannot be read, and `FileSystem` when the chunk file
	/// cannot be written.
	pub async fn DownloadChunk(
		&self,

		url:&str,

		chunk:&ChunkInfo,

		chunk_index:usize,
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
use crate::Downloader::DownloadManager::ChunkInfo::Struct as ChunkInfo;
use crate::Downloader::DownloadManager::Struct;
