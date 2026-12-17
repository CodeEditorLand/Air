//! # Air::Client::AirClient::IndexInfo: indexing summary
//!
//! ## What this is
//!
//! A plain record of indexing progress: files indexed and total size.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a data struct; the client owns populating it
//!   from the index.

#[derive(Debug, Clone)]
pub struct Struct {
	pub files_indexed:u32,

	pub total_size:u64,
}
