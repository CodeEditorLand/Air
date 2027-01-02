//! # LibraryAir::Indexing::Background::ReactorIndexer::View::Options::Default: default bounds of one background indexing owner

impl Default for super::Struct {
	fn default() -> Self {
		Self {
			Capacity: 64,

			Completion_Capacity: 64,

			Max_In_Flight:
				crate::Indexing::Background::MaxWatchProcessors::Const,

			Timeout: Duration::from_secs(300),

			Ledger: 32,

			Debounce: Duration::from_millis(500),

			Max_Pending: 4096,
		}
	}
}

use std::time::Duration;
