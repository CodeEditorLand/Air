//! # LibraryAir::Downloader::DownloadManager::Methods::Validate::DownloadWithRetry: download with retry and a circuit breaker built from `config.MaxRetries`, verifying the optional checksum and retrying failures up to the retry limit

impl DownloaderDownloadManager {
	/// Download with retry and a circuit breaker: build a retry policy from
	/// `config.MaxRetries`, check the breaker and cancellation state before
	/// each attempt, run `PerformDownload`, verify the checksum when one is
	/// configured, and retry on failure or checksum mismatch up to
	/// `config.MaxRetries` with `RetryManager` delays.
	///
	/// The breaker is created per call, so it cannot carry state across
	/// downloads.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the breaker is open and recovery
	/// fails, the download is cancelled, a checksum mismatch outlasts the
	/// retries, or the last attempt fails.
	pub async fn DownloadWithRetry(
		&self,

		DownloadID: &str,

		url: &str,

		destination: &PathBuf,

		config: &DownloadConfig,
	) -> Result<DownloadResult> {
		let RetryPolicy =
			crate::Resilience::Retry::RetryPolicy::RetryRetryPolicy {
				BackoffMultiplier: 2.0,

				BudgetPerMinute: 100,

				ErrorClassification: BBTreeMap::new(),

				InitialIntervalMs: 1000,

				JitterFactor: 0.1,

				MaxIntervalMs: 32000,

				MaxRetries: config.MaxRetries,
			};

		let RetryManager =
			crate::Resilience::Retry::RetryManager::RetryRetryManager::new(
				RetryPolicy.clone(),
			);

		let CircuitBreaker = crate::Resilience::CircuitBreaker::ResilienceCircuitBreaker::new(
			"downloader".to_string(),

			crate::Resilience::CircuitBreakerConfig::CircuitBreakerConfiguration::default(),
		);

		// `CanRetry` inserts the per-service budget on its first call and
		// returns `false` without consuming an attempt; prime it once so the
		// first failed attempt below can retry within the configured budget.
		let _ = RetryManager.CanRetry("downloader").await;

		let mut attempt = 0;

		loop {
			// Check circuit breaker state
			if CircuitBreaker.GetState().await
				== crate::Resilience::CircuitState::ResilienceCircuitState::Open
			{
				A!(Guard(
					CircuitBreaker.AttemptRecovery().await,
					AirError::Network(
						"Circuit breaker is open, too many recent failures"
							.to_string()
					)
				));
			}

			// Check for cancellation before attempting download
			match self.GetDownloadStatus(DownloadID).await {
				Some(status) => {
					if status.status == DownloadState::Cancelled {
						return Err(AirError::Network(
							"Download cancelled".to_string(),
						));
					}
				},

				None => {},
			}

			match self
				.PerformDownload(DownloadID, url, destination, config)
				.await
			{
				Ok(file_info) => {
					// Verify checksum if provided
					match ExpectedChecksumFromConfig(config) {
						Some(ref ExpectedChecksum) => {
							self.UpdateDownloadStatus(
								DownloadID,
								DownloadState::Verifying,
								Some(100.0),
								None,
							)
							.await?;

							match self
								.VerifyChecksum(destination, ExpectedChecksum)
								.await
							{
								Err(e) => {
									dev_log!(
										"update",
										"warn: [DownloadManager] Checksum \
										 verification failed [ID: {}]: {}",
										DownloadID,
										e
									);

									CircuitBreaker.RecordFailure().await;

									if attempt < config.MaxRetries
										&& RetryManager
											.CanRetry("downloader")
											.await
									{
										attempt += 1;

										let delay = RetryManager
											.CalculateRetryDelay(attempt);

										dev_log!(
											"update",
											"[DownloadManager] Retrying \
											 download [ID: {}] (attempt \
											 {}/{}) after {:?}",
											DownloadID,
											attempt + 1,
											config.MaxRetries + 1,
											delay
										);

										tokio::time::sleep(delay).await;

										continue;
									} else {
										return Err(AirError::Network(
											format!(
												"Checksum verification failed \
												 after {} retries: {}",
												attempt, e
											),
										));
									}
								},

								Ok(_) => {},
							}
						},

						None => {},
					}

					CircuitBreaker.RecordSuccess().await;

					return Ok(file_info);
				},

				Err(e) => {
					CircuitBreaker.RecordFailure().await;

					if attempt < config.MaxRetries
						&& RetryManager.CanRetry("downloader").await
					{
						attempt += 1;

						dev_log!(
							"update",
							"warn: [DownloadManager] Download failed [ID: \
							 {}], retrying (attempt {}/{}): {}",
							DownloadID,
							attempt + 1,
							config.MaxRetries + 1,
							e
						);

						tokio::time::sleep(
							RetryManager.CalculateRetryDelay(attempt),
						)
						.await;
					} else {
						return Err(e);
					}
				},
			}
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

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::{RwLock, Semaphore};

use crate::{
	AirError,
	ApplicationState::ApplicationState::ApplicationStateApplicationState as AppState,
	Configuration::ConfigurationManager,
	Downloader::{
		DownloadManager::{
			DownloaderDownloadManager,
			ExpectedChecksumFromConfig::Fn as ExpectedChecksumFromConfig,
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
