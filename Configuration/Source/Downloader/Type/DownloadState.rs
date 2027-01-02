//! # LibraryAir::Downloader::Type::DownloadState: fine-grained state of a single download

/// Fine-grained state of a single download.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TypeDownloadState {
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

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};
