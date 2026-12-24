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

impl Struct {
	/// Create `destination`, append each chunk's file in ascending `start`
	/// order and flush.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the destination cannot be created,
	/// a chunk file cannot be read, or a write or flush fails.
	pub async fn ReassembleChunks(
		&self,

		chunks:&[ChunkInfo],

		destination:&Path,
	) -> Result<()> {
		use tokio::io::AsyncWriteExt;

		let mut file =
			tokio::fs::File::create(destination).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create destination file: {}",
					e
				))
			})?;

		// Sort chunks by start position
		let mut sorted_chunks:Vec<_> = chunks.iter().collect();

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

		Ok(())
	}
}
