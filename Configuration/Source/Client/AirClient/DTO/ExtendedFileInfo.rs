//! # LibraryAir::Client::AirClient::DTO::ExtendedFileInfo: extended file info
//!
//! ## Contract
//!
//! - `DTOExtendedFileInfo`: plain record of extended file information:
//!   existence flag, size, MIME type, checksum and modified time.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the client owns populating it from the
//!   daemon.

/// Extended information for one file.
#[derive(Debug, Clone)]
pub struct DTOExtendedFileInfo {
	/// Whether the file exists on the daemon side.
	pub exists: bool,

	/// File size in bytes.
	pub size: u64,

	/// MIME type string.
	pub mime_type: String,

	/// SHA-256 checksum string.
	pub checksum: String,

	/// Last modification time.
	pub modified_time: u64,
}
