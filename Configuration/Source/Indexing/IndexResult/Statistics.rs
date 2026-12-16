//! # IndexResult::Statistics: the index's summary
//!
//! ## What this is
//!
//! Counts and totals describing an index: files, bytes, symbols, per-language
//! counts, when it was last updated and which version produced it.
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
