//! # Indexing::IndexResult: what one indexing run produced
//!
//! ## Contract
//!
//! - `Struct { files_indexed, total_size, duration_seconds, symbols_extracted,
//!   files_with_errors }`: the counters of one indexing run, including the
//!   number of files that failed.
//!
//! ## Limits
//!
//! - A plain record: it measures nothing itself and does not distinguish which
//!   files failed; `FileIndexer::IndexDirectory` fills the fields.

use bbtree::unsync::BBTreeMap;

pub mod Statistics {
	//! # Indexing::IndexResult::Statistics: the index's summary
	//!
	//! ## Contract
	//!
	//! - `Struct { file_count, total_size, total_symbols, language_counts,
	//!   last_updated, index_version }`: counts and totals describing an index,
	//!   stamped with the update time and the version that produced it.
	//!
	//! ## Limits
	//!
	//! - A plain record: it computes nothing and does not check that the counts
	//!   match `last_updated` or `index_version`; `FileIndexer` fills it from
	//!   the in-memory index.

	use super::BBTreeMap;

	/// Counts and totals describing an index at one update.
	#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
	pub struct IndexResultStatistics {
		/// Number of files in the index.
		pub file_count:u32,

		/// Total size of indexed files in bytes.
		pub total_size:u64,

		/// Total number of recorded symbols.
		pub total_symbols:u32,

		/// Number of indexed files per language name.
		pub language_counts:BBTreeMap<String, u32>,

		/// Time the index was last updated.
		pub last_updated:chrono::DateTime<chrono::Utc>,

		/// Version string of the index format.
		pub index_version:String,
	}

}

/// Counters from one `IndexDirectory` run.
#[derive(Debug, Clone)]
pub struct IndexingIndexResult {
	/// Number of files successfully indexed.
	pub files_indexed:u32,

	/// Total size of indexed files in bytes.
	pub total_size:u64,

	/// Time taken in seconds.
	pub duration_seconds:f64,

	/// Number of symbols extracted.
	pub symbols_extracted:u32,

	/// Number of files that failed to index.
	pub files_with_errors:u32,
}

