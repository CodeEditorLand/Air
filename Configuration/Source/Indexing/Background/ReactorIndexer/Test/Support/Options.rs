//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::Support::Options: test options with generous deadlines and a short debounce

/// Test options with generous deadlines and a short debounce.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Test) fn Fn() -> Options {
	Options {
		Capacity: 8,

		Completion_Capacity: 8,

		Max_In_Flight: 2,

		Timeout: Duration::from_secs(10),

		Ledger: 16,

		Debounce: Duration::from_millis(20),

		Max_Pending: 16,
	}
}

use std::time::Duration;

use crate::Indexing::Background::ReactorIndexer::View::Options::Struct as Options;
