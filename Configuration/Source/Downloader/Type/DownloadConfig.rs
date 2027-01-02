//! # LibraryAir::Downloader::Type::DownloadConfig: per-download configuration including URL, destination, checksum, and limits

pub mod ImplDefault;

/// Per-download configuration including URL, destination, checksum, and limits.
#[derive(Debug, Clone)]
pub struct DownloadConfiguration {
	/// Source URL.
	pub url: String,

	/// Destination path; empty means derive a name from the URL in the cache
	/// directory.
	pub destination: String,

	/// Expected SHA-256; empty means skip verification.
	pub checksum: String,

	/// Optional byte ceiling; `None` means unchecked.
	pub MaxFileSize: Option<u64>,

	/// Chunk size in bytes for chunked downloads.
	pub ChunkSize: usize,

	/// Retry budget after the first attempt.
	pub MaxRetries: u32,

	/// Per-request timeout in seconds.
	pub TimeoutSecs: u64,

	/// Queue priority.
	pub priority: DownloadPriority,

	/// Whether to check free space before transfer.
	pub ValidateDiskSpace: bool,
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Downloader::Type::DownloadPriority::TypeDownloadPriority as DownloadPriority;
