//! # LibraryAir::Client::AirClient::DTO::FileResult: one file search hit
//!
//! ## Contract
//!
//! - `DTOFileResult`: plain record of a file search match: path, size, match
//!   preview and line number.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the search owns producing matches.

/// One file search hit.
#[derive(Debug, Clone)]
pub struct DTOFileResult {
	/// Matched file path.
	pub path: String,

	/// File size in bytes.
	pub size: u64,

	/// Preview text around the match.
	pub match_preview: String,

	/// Line number of the match.
	pub line_number: u32,
}
