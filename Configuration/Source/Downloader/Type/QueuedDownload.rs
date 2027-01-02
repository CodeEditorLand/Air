//! # LibraryAir::Downloader::Type::QueuedDownload: entry in the priority download queue

/// Entry in the priority download queue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeQueuedDownload {
	/// Download id assigned when the entry was queued.
	#[serde(rename = "DownloadID")]
	pub DownloadID: String,

	/// Source URL.
	pub url: String,

	/// Destination path, already expanded.
	pub destination: PathBuf,

	/// Expected checksum; empty means unverified.
	pub checksum: String,

	/// Queue priority.
	pub priority: DownloadPriority,

	/// When the entry was added; orders equal priorities.
	pub AddedAt: chrono::DateTime<chrono::Utc>,

	/// Optional byte ceiling; `None` means unchecked.
	pub MaxFileSize: Option<u64>,

	/// Whether to check free space before transfer.
	pub ValidateDiskSpace: bool,
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Downloader::Type::DownloadPriority::TypeDownloadPriority as DownloadPriority;
