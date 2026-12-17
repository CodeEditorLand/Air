//! # Air::Client::AirClient::FileResult: one file search hit
//!
//! ## What this is
//!
//! A plain record of a file search match: path, size, match preview and line
//! number.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the search owns producing
//!   matches.

#[derive(Debug, Clone)]
pub struct Struct {
	pub path:String,

	pub size:u64,

	pub match_preview:String,

	pub line_number:u32,
}
