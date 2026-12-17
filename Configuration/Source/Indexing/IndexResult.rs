//! # Indexing::IndexResult: what one indexing run produced
//!
//! ## What this is
//!
//! The per-run result: how many files were indexed, how large they were, how
//! long it took, how many symbols came out and how many files failed.
//!
//! ## What it refuses
//!
//! - A hidden failure count: `files_with_errors` is part of the result, so a
//!   run that half-failed cannot be mistaken for a clean one.

pub mod Statistics {

	//! # IndexResult::Statistics: the index's summary
	//!
	//! ## What this is
	//!
	//! Counts and totals describing an index: files, bytes, symbols,
	//! per-language counts, when it was last updated and which version produced
	//! it.
	//!
	//! ## What it refuses
	//!
	//! - A silent staleness: `last_updated` and `index_version` travel with the
	//!   counts, so a reader can tell how old the numbers are.

	use std::collections::HashMap;

	#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
	pub struct Struct {
		pub file_count:u32,

		pub total_size:u64,

		pub total_symbols:u32,

		pub language_counts:HashMap<String, u32>,

		pub last_updated:chrono::DateTime<chrono::Utc>,

		pub index_version:String,
	}
}

#[derive(Debug, Clone)]
pub struct Struct {
	/// Number of files successfully indexed
	pub files_indexed:u32,

	/// Total size of indexed files in bytes
	pub total_size:u64,

	/// Time taken in seconds
	pub duration_seconds:f64,

	/// Number of symbols extracted
	pub symbols_extracted:u32,

	/// Number of files with errors
	pub files_with_errors:u32,
}
