//! # LibraryAir::Updates::Lifecycle::DownloadSession: a resumable download
//!
//! ## Contract
//!
//! - `DownloadSession`: state record of one in-progress download: `session_id`,
//!   `download_url`, `temp_path`, `downloaded_bytes`, `total_bytes`, `complete`
//!   and `cancelled`.
//!
//! ## Limits
//!
//! - Nothing at this level: state struct only; `UpdateManager` owns resuming
//!   and cancellation and enforces the `cancelled` flag.

/// Download session for resumable downloads.
#[derive(Debug, Clone)]
pub(in crate::Updates) struct DownloadSession {
	/// Session unique identifier.
	pub(in crate::Updates) session_id: String,

	/// Original update URL.
	pub(in crate::Updates) download_url: String,

	/// Current file path.
	pub(in crate::Updates) temp_path: PathBuf,

	/// Bytes downloaded so far.
	pub(in crate::Updates) downloaded_bytes: u64,

	/// Total file size.
	pub(in crate::Updates) total_bytes: u64,

	/// Whether download is complete.
	pub(in crate::Updates) complete: bool,

	/// Cancellation flag for download.
	pub(in crate::Updates) cancelled: bool,
}

use std::path::PathBuf;
