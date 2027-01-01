//! # LibraryAir::Client::AirClient::DTO::DownloadStreamChunk: one download chunk
//!
//! ## Contract
//!
//! - `DTODownloadStreamChunk`: plain record of one chunk from a streaming
//!   download: payload bytes, total and downloaded sizes, completion flag and
//!   error text.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the downloader owns progress and error
//!   reporting.

/// One chunk from a streaming download.
#[derive(Debug, Clone)]
pub struct DTODownloadStreamChunk {
	/// Payload bytes of this chunk.
	pub data: Vec<u8>,

	/// Total download size in bytes.
	pub total_size: u64,

	/// Bytes downloaded so far.
	pub downloaded: u64,

	/// Whether this is the final chunk.
	pub completed: bool,

	/// Error text, empty when no error occurred.
	pub error: String,
}
