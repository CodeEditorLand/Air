//! # LibraryAir::Downloader::DownloadManager::Methods::New::DownloadFileWithConfig: run the full download for `config`: sanitise the URL, resolve the destination, validate the path, register the download, check disk space and download with retry

impl DownloaderDownloadManager {
	/// Run the full download for `config`: sanitise the URL, resolve the
	/// destination (cache directory when empty), validate the path, register
	/// the download, check disk space when enabled, create parent
	/// directories, then download with retry. Marks the download `Completed`
	/// on success or `Failed` on error, removing the destination file on
	/// failure, and updates the statistics.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` for an invalid URL, `Configuration` for an
	/// empty or invalid destination, `FileSystem` for path or directory
	/// failures, and whatever the download attempt returned.
	pub async fn DownloadFileWithConfig(
		&self,

		config: DownloadConfig,
	) -> Result<DownloadResult> {
		// Honour the live `Downloader.Enabled` gate: a disabled downloader
		// refuses new work instead of continuing from startup configuration.
		if !self.AppState.GetConfiguration().await.Downloader.Enabled {
			return Err(AirError::Configuration(
				"Downloader is disabled in the live configuration".to_string(),
			));
		}

		// Validate and sanitise the URL
		let SanitizedURL = Self::ValidateAndSanitizeURL(&config.url)?;

		// Assign a request id for tracking
		let DownloadID = Utility::GenerateRequestID();

		dev_log!(
			"update",
			"[DownloadManager] Starting download [ID: {}] - URL: {}",
			DownloadID,
			SanitizedURL
		);

		// A sanitised URL cannot be empty; kept as a guard at the call site.
		if SanitizedURL.is_empty() {
			return Err(AirError::Network("URL cannot be empty".to_string()));
		}

		// Expand and validate destination path
		let Destination = if config.destination.is_empty() {
			// Generate filename from URL
			let Filename = SanitizedURL
				.split('/')
				.last()
				.and_then(|s| s.split('?').next())
				.unwrap_or("download.bin");

			self.CurrentCacheDirectory().await?.join(Filename)
		} else {
			ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
				&config.destination,
			)?
		};

		// Defensive: Validate file path security
		Utility::ValidateFilePath(Destination.to_str().ok_or_else(|| {
			AirError::Configuration("Invalid destination path".to_string())
		})?)?;

		// Prepare download metadata
		let ExpectedChecksum = if config.checksum.is_empty() {
			None
		} else {
			Some(config.checksum.clone())
		};

		// Register download in tracking system
		self.RegisterDownload(
			&DownloadID,
			&SanitizedURL,
			&Destination,
			ExpectedChecksum.clone(),
		)
		.await?;

		// Defensive: Validate disk space before download
		if config.ValidateDiskSpace {
			match config.MaxFileSize {
				Some(MaxSize) => {
					self.ValidateDiskSpace(
						&SanitizedURL,
						&Destination,
						MaxSize * 2,
					)
					.await?;
				},

				None => {
					self.ValidateDiskSpace(
						&SanitizedURL,
						&Destination,
						1024 * 1024 * 1024,
					)
					.await?; // Default 1GB check
				},
			}
		}

		// Create destination directory if it doesn't exist
		match Destination.parent() {
			Some(Parent) => {
				tokio::fs::create_dir_all(Parent).await.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to create destination directory: {}",
						e
					))
				})?;
			},

			None => {},
		}

		let Clock = Hosted::Time::System_Clock::New();

		let StartTime = Clock.Uptime();

		// Execute download with full resilience
		let Result = self
			.DownloadWithRetry(
				&DownloadID,
				&SanitizedURL,
				&Destination,
				&config,
			)
			.await;

		let Duration = Clock.Uptime().saturating_sub(StartTime);

		match Result {
			Ok(mut FileInfo) => {
				FileInfo.duration = Duration;

				// Update statistics
				self.UpdateStatistics(true, FileInfo.size, Duration).await;

				self.UpdateDownloadStatus(
					&DownloadID,
					DownloadState::Completed,
					Some(100.0),
					None,
				)
				.await?;

				dev_log!(
					"update",
					"[DownloadManager] Download completed [ID: {}] - Size: {} \
					 bytes in {:.2}s ({:.2} MB/s)",
					DownloadID,
					FileInfo.size,
					Duration.as_secs_f64(),
					FileInfo.size as f64 / 1_048_576.0 / Duration.as_secs_f64()
				);

				Ok(FileInfo)
			},

			Err(E) => {
				// Update statistics
				self.UpdateStatistics(false, 0, Duration).await;

				self.UpdateDownloadStatus(
					&DownloadID,
					DownloadState::Failed,
					None,
					Some(E.to_string()),
				)
				.await?;

				// Defensive: Clean up partial/failed download
				if Destination.exists() {
					let _ = tokio::fs::remove_file(&Destination).await;

					dev_log!(
						"update",
						"warn: [DownloadManager] Cleaned up failed download: \
						 {}",
						Destination.display()
					);
				}

				dev_log!(
					"update",
					"error: [DownloadManager] Download failed [ID: {}] - \
					 Error: {}",
					DownloadID,
					E
				);

				Err(E)
			},
		}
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
