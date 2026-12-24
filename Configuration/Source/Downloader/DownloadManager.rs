//! # LibraryAir::Downloader::DownloadManager: download queue authority
//!
//! ## Contract
//!
//! - `Struct::new(<AppState>) -> Result<Self>`: manager using the downloader
//!   section of `<AppState>` for the cache directory and timeout; creates the
//!   cache directory, a secured HTTP client, a 100 MB/s token bucket and a
//!   5-permit concurrency limiter, and marks the `downloader` service
//!   `Running`.
//! - `DownloadFileWithConfig(&self, <Config>) -> Result<DownloadResult>`:
//!   validates the URL and destination, registers the download, checks disk
//!   space when enabled, downloads with retry and circuit breaking, verifies
//!   the checksum when configured, and marks the download `Completed` or
//!   `Failed`.
//! - `DownloadFile(&self, <Url>, <Destination>, <Checksum>)`: the same path
//!   with `MaxRetries` and `TimeoutSecs` taken from the live `Downloader`
//!   section.
//! - `VerifyChecksum(&self, <File>, <Expected>) -> Result<()>` and
//!   `CalculateChecksum(&self, <File>) -> Result<String>`: SHA-256 comparison
//!   (case-insensitive, optional `sha256:` prefix) and computation.
//! - `QueueDownload(&self, <Url>, <Destination>, <Checksum>, <Priority>) ->
//!   Result<String>`: appends an entry and sorts the queue by descending
//!   priority then `AddedAt`; `ProcessQueue(&self) -> Result<Option<String>>`
//!   pops one entry and spawns its download.
//! - `CancelDownload`/`PauseDownload`/`ResumeDownload`: set the download's
//!   state; a cancelled transfer removes its `.tmp` file.
//! - `DownloadFileWithChunks(&self, <Url>, <Destination>, <Checksum>,
//!   <ChunkSizeMb>) -> Result<DownloadResult>`: for files of at least 50 MiB,
//!   fetches ranges in parallel and reassembles them; smaller files go through
//!   `DownloadFile`; a zero chunk size is refused with `AirError::Validation`.
//! - `MUST NOT` report a failed or unverified download as `Completed`
//!   (mechanism: `UpdateDownloadStatus(Failed)` on the error branch).
//! - `MUST` re-read the live `Downloader` section for the cache directory, HTTP
//!   client timeout, `Enabled` gate and per-download retry/timeout settings; a
//!   disabled live section refuses new downloads with
//!   `AirError::Configuration`; the cache directory is expanded and created
//!   when missing, and the HTTP client is rebuilt when `DownloadTimeoutSecs`
//!   changed.
//! - Refuses a URL whose scheme is not `http`/`https` or that has no host
//!   (mechanism: `Result` from `ValidateAndSanitizeURL`).
//!
//! ## Limits
//!
//! - `ValidateDiskSpace` canonicalises the destination path, so with
//!   `ValidateDiskSpace` enabled a destination that does not exist yet fails
//!   with `FileSystem`.
//! - Each `DownloadWithRetry` call builds a fresh circuit breaker, so it cannot
//!   trip across downloads.
//! - `ProcessQueue` spawns `DownloadFileWithConfig`, which generates its own
//!   download id, so the queued id is not the one used for status updates.
//! - `StartBackgroundTasks` stores the loop's `AbortHandle`;
//!   `StopBackgroundTasks` aborts the loop, cancels `Downloading` entries and
//!   marks the `downloader` service `Stopped`.
//! - No progress callbacks are invoked; progress is stored on `DownloadStatus`.
//! - `SetMaxConcurrentDownloads` clamps to `[1, 20]` and `SetBandwidthLimit`
//!   clamps to `[1, 1000]` MB/s.
//! - The `ConcurrentLimiter` permit count is still fixed at startup (5) and is
//!   changed only by `SetMaxConcurrentDownloads`, not by live configuration.
//! - Localhost and private-range hosts are rejected only in release builds;
//!   debug builds allow them.
//! - Implementation detail: `ExpectedChecksumFromConfig` is a private helper
//!   used only by `DownloadWithRetry`; `ParallelDownloadResult` is unused.
//! - `Default for DownloadStatistics` is implemented in this file rather than
//!   beside `DownloadStatistics` in `Downloader::Type`.

pub mod Methods;

pub mod ExpectedChecksumFromConfig;

pub mod ChunkInfo;

pub mod ParallelDownloadResult;

pub mod ImplDefault;

/// Download manager: queue, transfers, retries, verification and statistics.
pub struct Struct {
	/// Application state reference
	AppState:Arc<AppState>,

	/// Active downloads tracking
	ActiveDownloads:Arc<BBTreeMap<String, DownloadStatus>>,

	/// Download queue with priority ordering
	DownloadQueue:Arc<RwLock<VecDeque<QueuedDownload>>>,

	/// Download cache directory
	CacheDirectory:PathBuf,

	/// HTTP client with connection pooling, rebuilt when the configured
	/// `Downloader.DownloadTimeoutSecs` changes.
	client:Arc<RwLock<reqwest::Client>>,

	/// Timeout in seconds used to build `client`.
	ClientTimeoutSecs:Arc<AtomicU64>,

	/// Checksum verifier helper
	ChecksumVerifier:Arc<crate::Security::ChecksumVerifier::Struct>,

	/// Bandwidth limiter for global control
	BandwidthLimiter:Arc<Semaphore>,

	/// Token bucket for rate limiting
	TokenBucket:Arc<RwLock<TokenBucket>>,

	/// Concurrent download limiter
	ConcurrentLimiter:Arc<Semaphore>,

	/// Download statistics
	statistics:Arc<RwLock<DownloadStatistics>>,

	/// Abort handle of the loop spawned by `StartBackgroundTasks`
	BackgroundTask:Arc<RwLock<Option<tokio::task::AbortHandle>>>,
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
