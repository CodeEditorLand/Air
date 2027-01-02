//! # LibraryAir::Downloader::Type::DownloadStatistics: aggregate statistics across all downloads in this session

/// Aggregate statistics across all downloads in this session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDownloadStatistics {
	/// Download attempts recorded.
	pub TotalDownloads: u64,

	/// Attempts that completed successfully.
	pub SuccessfulDownloads: u64,

	/// Attempts that ended with an error.
	pub FailedDownloads: u64,

	/// Attempts cancelled by the caller.
	pub CancelledDownloads: u64,

	/// Total bytes of successful downloads.
	pub TotalBytesDownloaded: u64,

	/// Total elapsed seconds across successful downloads.
	pub TotalDownloadTimeSecs: f64,

	/// Total bytes over total time, in bytes per second.
	pub AverageDownloadRate: f64,

	/// Highest single-download rate seen, in bytes per second.
	pub PeakDownloadRate: u64,

	/// Downloads registered and not yet finished.
	pub ActiveDownloads: usize,

	/// Entries waiting in the queue.
	pub QueuedDownloads: usize,
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
