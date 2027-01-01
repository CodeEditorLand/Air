//! # LibraryAir::Client::AirClient::DTO::FileInfo: one downloaded file
//!
//! ## Contract
//!
//! - `DTOFileInfo`: plain record of a downloaded file: path, size and checksum.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the downloader owns populating and
//!   verifying it.

/// One downloaded file.
#[derive(Debug, Clone)]
pub struct DTOFileInfo {
	/// Local path of the downloaded file.
	pub file_path: String,

	/// File size in bytes.
	pub file_size: u64,

	/// Checksum string reported by the daemon.
	pub checksum: String,
}
