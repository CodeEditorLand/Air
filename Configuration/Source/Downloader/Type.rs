//! # LibraryAir::Downloader::Type: download lifecycle value types
//!
//! ## Contract
//!
//! - `DownloadState`, `DownloadPriority`, `DownloadStatus`, `QueuedDownload`,
//!   `DownloadResult`, `DownloadStatistics`, `ProgressCallback`,
//!   `DownloadConfig`: the shared data contract of `DownloadManager`, IPC
//!   callers and tests.
//! - `DownloadConfig::default()`: `ChunkSize` 1 MiB, `MaxRetries` 3,
//!   `TimeoutSecs` 300, `ValidateDiskSpace` true, `Normal` priority.
//!
//! ## Limits
//!
//! - Value types only: no state transitions, no validation and no verification;
//!   `DownloadManager` owns those.
//! - `ProgressCallback` is declared but the current manager registers and
//!   invokes no callbacks.

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

/// Fine-grained state of a single download.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DownloadState {

	/// Registered but not yet started.
	Pending,

	/// Waiting in the priority queue.
	Queued,

	/// Transfer in progress.
	Downloading,

	/// Transfer finished; checksum is being verified.
	Verifying,

	/// Finished and committed to the destination.
	Completed,

	/// Ended with an error.
	Failed,

	/// Cancelled by the caller.
	Cancelled,

	/// Suspended; may be resumed.
	Paused,

	/// Resume requested; the transfer is restarting.
	Resuming,
}

/// Scheduling priority for the download queue.
#[derive(
	Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord,
)]
pub enum DownloadPriority {
	/// Runs first.
	High = 3,

	/// Default priority.
	Normal = 2,

	/// Runs after `Normal` work.
	Low = 1,

	/// Runs only when nothing else is queued.
	Background = 0,
}

/// Live status snapshot for one active download.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadStatus {
	/// Caller-visible download id; serialized as `DownloadId`.
	#[serde(rename = "DownloadId")]
	pub DownloadID:String,

	/// Source URL.
	pub url:String,

	/// Final path of the file.
	pub destination:PathBuf,

	/// Expected total size in bytes; 0 when unknown.
	pub TotalSize:u64,

	/// Bytes written so far.
	pub downloaded:u64,

	/// Completion percentage, 0.0 to 100.0.
	pub progress:f32,

	/// Current lifecycle state.
	pub status:DownloadState,

	/// Last error message, if any.
	pub error:Option<String>,

	/// When the download was registered.
	pub StartedAt:Option<chrono::DateTime<chrono::Utc>>,

	/// When the download reached `Completed` or `Failed`.
	pub CompletedAt:Option<chrono::DateTime<chrono::Utc>>,

	/// Chunks finished so far (chunked downloads).
	pub ChunksCompleted:usize,

	/// Chunks planned; 1 for a single-stream download.
	pub TotalChunks:usize,

	/// Most recently measured rate in bytes per second.
	pub DownloadRateBytesPerSec:u64,

	/// Checksum requested by the caller, if any.
	pub ExpectedChecksum:Option<String>,

	/// Checksum computed from the downloaded file, if any.
	pub ActualChecksum:Option<String>,
}

/// Entry in the priority download queue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedDownload {
	/// Download id assigned when the entry was queued.
	#[serde(rename = "DownloadId")]
	pub DownloadID:String,

	/// Source URL.
	pub url:String,

	/// Destination path, already expanded.
	pub destination:PathBuf,

	/// Expected checksum; empty means unverified.
	pub checksum:String,

	/// Queue priority.
	pub priority:DownloadPriority,

	/// When the entry was added; orders equal priorities.
	pub AddedAt:chrono::DateTime<chrono::Utc>,

	/// Optional byte ceiling; `None` means unchecked.
	pub MaxFileSize:Option<u64>,

	/// Whether to check free space before transfer.
	pub ValidateDiskSpace:bool,
}

/// Final outcome of a completed download.
#[derive(Debug, Clone)]
pub struct DownloadResult {
	/// Committed file path.
	pub path:String,

	/// Bytes downloaded.
	pub size:u64,

	/// Computed SHA-256 hex digest.
	pub checksum:String,

	/// Elapsed time of the download.
	pub duration:Duration,

	/// Average bytes per second; 0 when the producer left it unfilled.
	pub AverageRate:u64,
}

/// Aggregate statistics across all downloads in this session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadStatistics {
	/// Download attempts recorded.
	pub TotalDownloads:u64,

	/// Attempts that completed successfully.
	pub SuccessfulDownloads:u64,

	/// Attempts that ended with an error.
	pub FailedDownloads:u64,

	/// Attempts cancelled by the caller.
	pub CancelledDownloads:u64,

	/// Total bytes of successful downloads.
	pub TotalBytesDownloaded:u64,

	/// Total elapsed seconds across successful downloads.
	pub TotalDownloadTimeSecs:f64,

	/// Total bytes over total time, in bytes per second.
	pub AverageDownloadRate:f64,

	/// Highest single-download rate seen, in bytes per second.
	pub PeakDownloadRate:u64,

	/// Downloads registered and not yet finished.
	pub ActiveDownloads:usize,

	/// Entries waiting in the queue.
	pub QueuedDownloads:usize,
}

/// Type alias for progress callbacks registered with a download.
pub type ProgressCallback = Arc<dyn Fn(DownloadStatus) + Send + Sync>;

/// Per-download configuration including URL, destination, checksum, and limits.
#[derive(Debug, Clone)]
pub struct DownloadConfig {
	/// Source URL.
	pub url:String,

	/// Destination path; empty means derive a name from the URL in the cache
	/// directory.
	pub destination:String,

	/// Expected SHA-256; empty means skip verification.
	pub checksum:String,

	/// Optional byte ceiling; `None` means unchecked.
	pub MaxFileSize:Option<u64>,

	/// Chunk size in bytes for chunked downloads.
	pub ChunkSize:usize,

	/// Retry budget after the first attempt.
	pub MaxRetries:u32,

	/// Per-request timeout in seconds.
	pub TimeoutSecs:u64,

	/// Queue priority.
	pub priority:DownloadPriority,

	/// Whether to check free space before transfer.
	pub ValidateDiskSpace:bool,
}

impl Default for DownloadConfig {
	fn default() -> Self {
		Self {
			ChunkSize:1024 * 1024,

			MaxFileSize:None,

			MaxRetries:3,

			TimeoutSecs:300,

			ValidateDiskSpace:true,

			checksum:String::new(),

			destination:String::new(),

			priority:DownloadPriority::Normal,

			url:String::new(),
		}
	}
}
