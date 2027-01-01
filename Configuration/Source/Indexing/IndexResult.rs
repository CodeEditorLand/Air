//! # Indexing::IndexResult: what one indexing run produced
//!
//! ## Contract
//!
//! - `IndexingIndexResult { files_indexed, total_size, duration_seconds,
//!   symbols_extracted, files_with_errors }`: the body of one indexing-run
//!   result, including the number of files that failed; `IndexResultKind` binds
//!   this body and `IndexResultRow =
//!   Common::Notice::Container<IndexResultKind>` is the canonical public row.
//!
//! ## Limits
//!
//! - A plain record: it measures nothing itself and does not distinguish which
//!   files failed; `FileIndexer::IndexDirectory` fills the fields.

use bbtree::unsync::BBTreeMap;

pub mod Statistics {
	//! # Indexing::IndexResult::Statistics: the index's summary
	//!
	//! - `IndexResultStatistics { file_count, total_size, total_symbols,
	//!   language_counts, last_updated, index_version }`: the body of one index
	//!   statistics snapshot (counts and totals describing an index, stamped
	//!   with the update time and the version that produced it);
	//!   `IndexResultStatisticsKind` binds this body and
	//!   `IndexResultStatisticsRow =
	//!   Common::Notice::Container<IndexResultStatisticsKind>` is the canonical
	//!   public row.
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
		pub file_count: u32,

		/// Total size of indexed files in bytes.
		pub total_size: u64,

		/// Total number of recorded symbols.
		pub total_symbols: u32,

		/// Number of indexed files per language name.
		pub language_counts: BBTreeMap<String, u32>,

		/// Time the index was last updated.
		pub last_updated: chrono::DateTime<chrono::Utc>,

		/// Version string of the index format.
		pub index_version: String,
	}

	/// Validates one index statistics row body.
	fn Validate_IndexResultStatistics(
		_Body: &IndexResultStatistics,
	) -> Result<(), String> {
		Ok(())
	}

	// Kind subject for one index statistics row.
	Common::Define_Notice_Kind!(
		IndexResultStatisticsKind,
		"AirIndexingIndexResultStatistics",
		IndexResultStatistics,
		Columns = [
			"file_count",
			"total_size",
			"total_symbols",
			"language_counts",
			"last_updated",
			"index_version"
		],
		Validate = Validate_IndexResultStatistics
	);

	/// Canonical Container row for one index statistics snapshot.
	pub type IndexResultStatisticsRow =
		Common::Notice::Container<IndexResultStatisticsKind>;

	impl IndexResultStatistics {
		/// Stable NoticeID for one index statistics row.
		pub fn Notice_ID(&self) -> String {
			String::from("AirIndexingIndexResultStatistics:Index")
		}

		/// Converts this body into its canonical Container row.
		pub fn Into_Row(self) -> IndexResultStatisticsRow {
			IndexResultStatisticsRow::From_Body(self.Notice_ID(), self)
		}
	}
}

/// Counters from one `IndexDirectory` run.
#[derive(Debug, Clone)]
pub struct IndexingIndexResult {
	/// Number of files successfully indexed.
	pub files_indexed: u32,

	/// Total size of indexed files in bytes.
	pub total_size: u64,

	/// Time taken in seconds.
	pub duration_seconds: f64,

	/// Number of symbols extracted.
	pub symbols_extracted: u32,

	/// Number of files that failed to index.
	pub files_with_errors: u32,
}

/// Validates one indexing run result row body.
fn Validate_IndexResult(_Body: &IndexingIndexResult) -> Result<(), String> {
	Ok(())
}

// Kind subject for one indexing run result row.
Common::Define_Notice_Kind!(
	IndexResultKind,
	"AirIndexingIndexResult",
	IndexingIndexResult,
	Columns = [
		"files_indexed",
		"total_size",
		"duration_seconds",
		"symbols_extracted",
		"files_with_errors"
	],
	Validate = Validate_IndexResult
);

/// Canonical Container row for one indexing run result.
pub type IndexResultRow = Common::Notice::Container<IndexResultKind>;

impl IndexingIndexResult {
	/// Stable NoticeID for one indexing run result row.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingIndexResult:Directory")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> IndexResultRow {
		IndexResultRow::From_Body(self.Notice_ID(), self)
	}
}
