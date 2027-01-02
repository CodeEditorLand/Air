//! # LibraryAir::Downloader::Type::DownloadResult: final outcome of a completed download

/// Final outcome of a completed download.
#[derive(Debug, Clone)]
pub struct TypeDownloadResult {
	/// Committed file path.
	pub path: String,

	/// Bytes downloaded.
	pub size: u64,

	/// Computed SHA-256 hex digest.
	pub checksum: String,

	/// Elapsed time of the download.
	pub duration: Duration,

	/// Average bytes per second; 0 when the producer left it unfilled.
	pub AverageRate: u64,
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
