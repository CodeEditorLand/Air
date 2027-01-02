//! # LibraryAir::Downloader::DownloadManager::Methods::Validate::PerformDownload: perform one streamed download: take a permit, mark `Downloading`, resume an existing `.tmp` with `Range`, stream through the token bucket, rename to `destination` and store the SHA-256

impl DownloaderDownloadManager {
	/// Perform one streamed download: take a concurrency permit, mark
	/// `Downloading`, resume from an existing `.tmp` file with a `Range`
	/// header, stream chunks into the temp file (honouring `Paused` and
	/// `Cancelled`), throttle through the token bucket, then rename to
	/// `destination`, compute and store the SHA-256, and return the result.
	///
	/// The returned `DownloadResult` has `duration` zero and `AverageRate`
	/// zero; the caller fills `duration`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when no concurrency permit is available,
	/// `Network` for a failed request, non-success status, cancelled state or
	/// stream error, and `FileSystem` when the temp file cannot be opened,
	/// written, flushed or renamed.
	pub async fn PerformDownload(
		&self,

		DownloadID: &str,

		url: &str,

		destination: &PathBuf,

		config: &DownloadConfig,
	) -> Result<DownloadResult> {
		// Acquire concurrent download permit
		let _concurrent_permit =
			self.ConcurrentLimiter.acquire().await.map_err(|e| {
				AirError::Internal(format!(
					"Failed to acquire download permit: {}",
					e
				))
			})?;

		self.UpdateDownloadStatus(
			DownloadID,
			DownloadState::Downloading,
			Some(0.0),
			None,
		)
		.await?;

		// Create temporary file for atomic commit
		let TempDestination = destination.with_extension("tmp");

		// Support resume by checking existing file size
		let mut ExistingSize: u64 = 0;

		if TempDestination.exists() {
			match tokio::fs::metadata(&TempDestination).await {
				Ok(metadata) => {
					ExistingSize = metadata.len();

					dev_log!(
						"update",
						"[DownloadManager] Resuming download from {} bytes",
						ExistingSize
					);
				},

				Err(_) => {},
			}
		}

		// Build request with Range header for resume
		let Client = self.CurrentClient().await?;

		let mut req =
			Client.get(url).timeout(Duration::from_secs(config.TimeoutSecs));

		if ExistingSize > 0 {
			req = req.header(
				reqwest::header::RANGE,
				format!("bytes={}-", ExistingSize),
			);

			// Resume only when the remote resource still exists.
			req = req.header(reqwest::header::IF_MATCH, "*");
		}

		let response = req.send().await.map_err(|e| {
			AirError::Network(format!("Failed to start download: {}", e))
		})?;

		// The response already follows redirects; log the final URL when it
		// differs from the requested one.
		let FinalURL = response.url().clone();

		let response = if FinalURL.as_str() != url {
			dev_log!("update", "[DownloadManager] Redirected to: {}", FinalURL);

			response
		} else {
			response
		};

		// Validate response status
		let StatusCode = response.status();

		if !StatusCode.is_success()
			&& StatusCode != reqwest::StatusCode::PARTIAL_CONTENT
		{
			return Err(AirError::Network(format!(
				"Download failed with status: {}",
				StatusCode
			)));
		}

		// A server that ignores `Range` answers with 200 and the whole body.
		// Restart from zero and truncate the partial temp file instead of
		// appending the full body to it.
		if ExistingSize > 0
			&& StatusCode != reqwest::StatusCode::PARTIAL_CONTENT
		{
			ExistingSize = 0;
		}

		// Get total size (handle both fresh and resume scenarios)
		let TotalSize = match response.content_length() {
			Some(cl) => {
				if StatusCode == reqwest::StatusCode::PARTIAL_CONTENT {
					cl + ExistingSize
				} else {
					cl
				}
			},

			None => 0,
		};

		// Defensive: Validate file size if max size specified
		match config.MaxFileSize {
			Some(max_size) => {
				if TotalSize > 0 && TotalSize > max_size {
					return Err(AirError::Network(format!(
						"File too large: {} bytes exceeds maximum allowed \
						 size: {} bytes",
						TotalSize, max_size
					)));
				}
			},

			None => {},
		}

		// Append only when the server honoured the range; otherwise start a
		// fresh temp file.
		let mut OpenOptions = tokio::fs::OpenOptions::new();

		OpenOptions.create(true).write(true);

		if ExistingSize > 0 {
			OpenOptions.append(true);
		} else {
			OpenOptions.truncate(true);
		}

		let mut file =
			OpenOptions.open(&TempDestination).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to open destination file: {}",
					e
				))
			})?;

		let mut downloaded = ExistingSize;

		let Clock = Hosted::Time::System_Clock::New();

		let mut LastProgressUpdate = Clock.Uptime();

		let BytesStream = response.bytes_stream();

		tokio::pin!(BytesStream);

		while let Some(result) = BytesStream.next().await {
			// Check for pause/cancel before processing chunk
			match self.GetDownloadStatus(DownloadID).await {
				Some(status) => {
					match status.status {
						DownloadState::Cancelled => {
							// Clean up temporary file
							let _ =
								tokio::fs::remove_file(&TempDestination).await;

							return Err(AirError::Network(
								"Download cancelled".to_string(),
							));
						},

						DownloadState::Paused => {
							// Wait until resumed or cancelled
							loop {
								tokio::time::sleep(Duration::from_millis(250))
									.await;

								match self.GetDownloadStatus(DownloadID).await {
									Some(s) => {
										match s.status {
											DownloadState::Paused => continue,

											DownloadState::Cancelled => {
												let _ = tokio::fs::remove_file(
													&TempDestination,
												)
												.await;

												return Err(AirError::Network(
													"Download cancelled"
														.to_string(),
												));
											},

											_ => {
												dev_log!(
													"update",
													"[DownloadManager] \
													 Resuming paused download \
													 [ID: {}]",
													DownloadID
												);

												break;
											},
										}
									},

									None => {
										break;
									},
								}
							}
						},

						_ => {},
					}
				},

				None => {},
			}

			match result {
				Ok(chunk) => {
					// Apply bandwidth throttling using token bucket
					let ChunkSize = chunk.len();

					{
						let mut bucket = self.TokenBucket.write().await;

						match bucket.consume(ChunkSize as u64).await {
							Err(e) => {
								dev_log!(
									"update",
									"warn: [DownloadManager] Bandwidth \
									 throttling error: {}, continuing anyway",
									e
								);
							},

							Ok(_) => {},
						}
					}

					file.write_all(&chunk).await.map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to write file: {}",
							e
						))
					})?;

					downloaded += ChunkSize as u64;

					// Update progress (throttled to avoid excessive updates)
					if Clock.Uptime().saturating_sub(LastProgressUpdate)
						> Duration::from_millis(500)
					{
						LastProgressUpdate = Clock.Uptime();

						if TotalSize > 0 {
							self.UpdateDownloadStatus(
								DownloadID,
								DownloadState::Downloading,
								Some(
									(downloaded as f32 / TotalSize as f32)
										* 100.0,
								),
								None,
							)
							.await?;
						}

						// Calculate and update download rate
						let rate = self
							.CalculateDownloadRate(DownloadID, downloaded)
							.await;

						self.UpdateDownloadRate(DownloadID, rate).await;
					}
				},

				Err(e) => {
					// Defensive: Check if this is a timeout
					if e.is_timeout() || e.is_connect() {
						dev_log!(
							"update",
							"warn: [DownloadManager] Connection/timeout \
							 error, may retry: {}",
							e
						);

						return Err(AirError::Network(format!(
							"Network error: {}",
							e
						)));
					}

					return Err(AirError::Network(format!(
						"Failed to read response: {}",
						e
					)));
				},
			}
		}

		// Final progress update
		self.UpdateDownloadStatus(
			DownloadID,
			DownloadState::Downloading,
			Some(100.0),
			None,
		)
		.await?;

		// Flush file to ensure all data is written
		file.flush().await.map_err(|e| {
			AirError::FileSystem(format!("Failed to flush file: {}", e))
		})?;

		// Atomic rename from temp to final destination
		tokio::fs::rename(&TempDestination, destination).await.map_err(
			|e| {
				AirError::FileSystem(format!(
					"Failed to commit download: {}",
					e
				))
			},
		)?;

		// Calculate checksum for verification
		let checksum = self.CalculateChecksum(destination).await?;

		// Update status with final checksum
		self.UpdateActualChecksum(DownloadID, &checksum).await;

		use tokio::io::AsyncWriteExt;
		use futures_util::StreamExt;

		Ok(DownloadResult {
			AverageRate: 0,
			checksum,
			duration: Duration::from_secs(0),
			path: A!(destination |> Lossy),
			size: downloaded,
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
