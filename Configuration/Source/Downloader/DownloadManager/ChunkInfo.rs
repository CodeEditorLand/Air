//! # LibraryAir::Downloader::DownloadManager::ChunkInfo: byte range and temp-file location for one chunk of a chunked download

/// Byte range and temp-file location for one chunk of a chunked download.
#[derive(Debug, Clone)]
pub struct DownloadManagerChunkInfo {
	/// First byte of the range, inclusive.
	pub start: u64,

	/// Last byte of the range, inclusive.
	pub end: u64,

	/// Bytes downloaded into `temp_path` so far; always 0 in the current
	/// implementation.
	pub downloaded: u64,

	/// File holding this chunk's bytes.
	pub temp_path: PathBuf,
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
