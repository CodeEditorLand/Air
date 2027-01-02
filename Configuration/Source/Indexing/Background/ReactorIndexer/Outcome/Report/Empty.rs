//! # LibraryAir::Indexing::Background::ReactorIndexer::Outcome::Report::Empty: empty report of a kind under a generation

impl super::Struct {
	/// Empty report of `Kind` under `Generation`.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) fn Empty(
		Kind: Job_Kind,
		Generation: u64,
	) -> Self {
		Self {
			Kind,

			Generation,

			Files_Indexed: 0,

			Files_Removed: 0,

			Failures: 0,

			Watched_Paths: 0,

			Skipped_Paths: 0,

			Watcher: None,
		}
	}
}

use crate::Indexing::Background::ReactorIndexer::Vocabulary::Job_Kind::Enum as Job_Kind;
