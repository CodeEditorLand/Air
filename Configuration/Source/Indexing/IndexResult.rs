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

pub mod Statistics;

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
