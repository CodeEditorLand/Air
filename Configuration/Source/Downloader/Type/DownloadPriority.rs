//! # LibraryAir::Downloader::Type::DownloadPriority: scheduling priority for the download queue

/// Scheduling priority for the download queue.
#[derive(
	Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord,
)]
pub enum TypeDownloadPriority {
	/// Runs first.
	High = 3,

	/// Default priority.
	Normal = 2,

	/// Runs after `Normal` work.
	Low = 1,

	/// Runs only when nothing else is queued.
	Background = 0,
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
