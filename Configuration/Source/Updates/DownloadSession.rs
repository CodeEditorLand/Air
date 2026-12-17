//! # Air::Updates::DownloadSession: a resumable download
//!
//! ## What this is
//!
//! The state of an in-progress resumable download: session id, URL, temp
//! path, bytes downloaded/total, completion and cancellation flags.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a state struct; the downloader owns resuming
//!   and cancellation.

use std::path::PathBuf;

/// Download session for resumable downloads
#[derive(Debug, Clone)]
pub(super) struct DownloadSession {
	/// Session unique identifier
	pub(super) session_id:String,

	/// Original update URL
	pub(super) download_url:String,

	/// Current file path
	pub(super) temp_path:PathBuf,

	/// Bytes downloaded so far
	pub(super) downloaded_bytes:u64,

	/// Total file size
	pub(super) total_bytes:u64,

	/// Whether download is complete
	pub(super) complete:bool,

	/// Cancellation flag for download
	pub(super) cancelled:bool,
}
