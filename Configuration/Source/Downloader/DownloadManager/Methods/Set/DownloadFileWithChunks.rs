//! # LibraryAir::Downloader::DownloadManager::Methods::Set::DownloadFileWithChunks: download a large file in parallel ranges: HEAD size probe, fallback to `DownloadFile` below 50 MiB, up to four `Range` fetches into `<destination>.chunks`, reassembly and optional checksum verification

impl DownloaderDownloadManager {
	/// Download a large file in parallel ranges: `ValidateAndSanitizeURL`,
	/// a HEAD request for the size, a fall back to `DownloadFile` below
	/// 50 MiB, up to four concurrent `Range` fetches into a
	/// `<destination>.chunks` directory, reassembly sorted by start byte,
	/// removal of the chunk directory and checksum verification when
	/// `checksum` is non-empty.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` for an invalid URL, a failed HEAD request
	/// or missing `Content-Length`, a non-206 chunk response or a checksum
	/// mismatch; `AirError::Validation` when `chunk_size_mb` is 0;
	/// `FileSystem` when the chunk directory, a chunk file, the destination or
	/// the reassembly fails.
	pub async fn DownloadFileWithChunks(
		&self,

		url: String,

		destination: String,

		checksum: String,

		chunk_size_mb: usize,
	) -> Result<DownloadResult> {
		dev_log!(
			"update",
			"[DownloadManager] Starting chunked download - URL: {}, Chunk \
			 size: {} MB",
			url,
			chunk_size_mb
		);

		// Defensive: Validate URL first
		let sanitized_url = Self::ValidateAndSanitizeURL(&url)?;

		// Refuse a zero chunk size instead of dividing by zero below.
		if chunk_size_mb == 0 {
			return Err(AirError::Validation(
				"chunk_size_mb must be greater than 0".to_string(),
			));
		}

		// Get file size first using HEAD request
		let total_size = self.GetRemoteFileSize(&sanitized_url).await?;

		dev_log!(
			"update",
			"[DownloadManager] Remote file size: {} bytes",
			total_size
		);

		// For small files, use normal download
		// 50MB

		if total_size < (50 * 1024 * 1024) {
			dev_log!(
				"update",
				"[DownloadManager] File too small for chunked download, using \
				 normal download"
			);

			return self.DownloadFile(url, destination, checksum).await;
		}

		// Calculate number of chunks
		let chunk_size = (chunk_size_mb * 1024 * 1024) as u64;

		let num_chunks = ((total_size + chunk_size - 1) / chunk_size) as usize;

		// Max 4 concurrent chunks
		let num_concurrent = num_chunks.min(4);

		dev_log!(
			"update",
			"[DownloadManager] Downloading in {} chunks ({} concurrent)",
			num_chunks,
			num_concurrent
		);

		let DownloadID = Utility::GenerateRequestID();

		let DestinationPath = if destination.is_empty() {
			self.CurrentCacheDirectory()
				.await?
				.join(sanitized_url.split('/').last().unwrap_or("download.bin"))
		} else {
			ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
				&destination,
			)?
		};

		// Create temporary directory for chunks
		let temp_dir = DestinationPath.with_extension("chunks");

		tokio::fs::create_dir_all(&temp_dir).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create temp directory: {}",
				e
			))
		})?;

		// Initialize chunk tracking
		let mut chunks = Vec::with_capacity(num_chunks);

		for i in 0..num_chunks {
			let start = (i as u64) * chunk_size;

			let end = std::cmp::min(start + chunk_size - 1, total_size - 1);

			chunks.push(ChunkInfo {
				downloaded: 0,
				end,
				start,
				temp_path: temp_dir.join(format!("chunk_{:04}", i)),
			});
		}

		// Track overall progress
		let downloaded_tracker = Arc::new(RwLock::new(0u64));

		let completed_tracker = Arc::new(RwLock::new(0usize));

		// Download chunks in parallel
		let mut handles = Vec::new();

		for (i, chunk) in chunks.iter().enumerate() {
			let manager = self.clone();

			let url_clone = sanitized_url.clone();

			let chunk_clone = chunk.clone();

			let downloaded_tracker = downloaded_tracker.clone();

			let completed_tracker = completed_tracker.clone();

			let handle = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					manager.DownloadChunk(&url_clone, &chunk_clone, i).await?;

					// Update progress
					{
						let mut downloaded = downloaded_tracker.write().await;

						let mut completed = completed_tracker.write().await;

						*downloaded += chunk_clone.end - chunk_clone.start + 1;
						*completed += 1;

						dev_log!(
							"update",
							"Chunk {} completed ({}/{}) - Progress: {:.1}%",
							i + 1,
							*completed,
							num_chunks,
							(*downloaded as f32 / total_size as f32) * 100.0
						);
					}

					Ok::<_, AirError>(())
				},
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime");

			// Limit concurrency
			if (i + 1) % num_concurrent == 0 {
				for handle in handles.drain(..) {
					handle.await??;
				}
			}

			handles.push(handle);
		}

		// Wait for remaining chunks
		for handle in handles {
			handle.await??;
		}

		// Reassemble chunks
		dev_log!(
			"update",
			"[DownloadManager] Reassembling chunks into final file"
		);

		self.ReassembleChunks(&chunks, &DestinationPath).await?;

		// Clean up temporary directory
		tokio::fs::remove_dir_all(&temp_dir).await.map_err(|e| {
			dev_log!(
				"update",
				"warn: [DownloadManager] Failed to clean up temp directory: {}",
				e
			);

			AirError::FileSystem(e.to_string())
		})?;

		// Verify checksum
		if !checksum.is_empty() {
			self.VerifyChecksum(&DestinationPath, &checksum).await?;
		}

		dev_log!(
			"update",
			"[DownloadManager] Chunked download completed successfully"
		);

		Ok(DownloadResult {
			AverageRate: 0,
			checksum: self.CalculateChecksum(&DestinationPath).await?,
			duration: Duration::from_secs(0),
			path: A!(DestinationPath |> Lossy),
			size: total_size,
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
