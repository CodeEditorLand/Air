//! # LibraryAir::Client::AirClient::DTO::IndexInfo: indexing summary
//!
//! ## Contract
//!
//! - `DTOIndexInfo`: plain record of indexing progress: files indexed and total
//!   size.
//!
//! ## Limits
//!
//! - Nothing at this level: data struct; the client owns populating it from the
//!   daemon's index response.

#[derive(Debug, Clone)]
pub struct DTOIndexInfo {
	/// Number of files indexed.
	pub files_indexed: u32,

	/// Total size of the indexed files in bytes.
	pub total_size: u64,
}
