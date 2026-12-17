//! # Air::Client::AirClient::FileInfo: one downloaded file
//!
//! ## What this is
//!
//! A plain record of a downloaded file: path, size and checksum.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the downloader owns populating
//!   and verifying it.

#[derive(Debug, Clone)]
pub struct Struct {
	pub file_path:String,

	pub file_size:u64,

	pub checksum:String,
}
