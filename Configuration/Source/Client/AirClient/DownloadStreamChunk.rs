//! # Air::Client::AirClient::DownloadStreamChunk: one download chunk
//!
//! ## What this is
//!
//! A plain record of one chunk from a streaming download: payload bytes,
//! total/downloaded sizes, completion flag and error text.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the downloader owns progress
//!   and error reporting.

#[derive(Debug, Clone)]
pub struct Struct {
	pub data:Vec<u8>,

	pub total_size:u64,

	pub downloaded:u64,

	pub completed:bool,

	pub error:String,
}
