//! # LibraryAir::Downloader::Type::DownloadStatus: live status snapshot for one active download

/// Live status snapshot for one active download.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDownloadStatus {
	/// Caller-visible download id; serialized as `DownloadID`.
	#[serde(rename = "DownloadID")]
	pub DownloadID: String,

	/// Source URL.
	pub url: String,

	/// Final path of the file.
	pub destination: PathBuf,

	/// Expected total size in bytes; 0 when unknown.
	pub TotalSize: u64,

	/// Bytes written so far.
	pub downloaded: u64,

	/// Completion percentage, 0.0 to 100.0.
	pub progress: f32,

	/// Current lifecycle state.
	pub status: DownloadState,

	/// Last error message, if any.
	pub error: Option<String>,

	/// When the download was registered.
	pub StartedAt: Option<chrono::DateTime<chrono::Utc>>,

	/// When the download reached `Completed` or `Failed`.
	pub CompletedAt: Option<chrono::DateTime<chrono::Utc>>,

	/// Chunks finished so far (chunked downloads).
	pub ChunksCompleted: usize,

	/// Chunks planned; 1 for a single-stream download.
	pub TotalChunks: usize,

	/// Most recently measured rate in bytes per second.
	pub DownloadRateBytesPerSec: u64,

	/// Checksum requested by the caller, if any.
	pub ExpectedChecksum: Option<String>,

	/// Checksum computed from the downloaded file, if any.
	pub ActualChecksum: Option<String>,
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Downloader::Type::DownloadState::TypeDownloadState as DownloadState;
