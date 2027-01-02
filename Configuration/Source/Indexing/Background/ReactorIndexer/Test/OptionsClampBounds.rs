//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::OptionsClampBounds: every bound is clamped into its documented range

/// Every bound is clamped into its documented range.
#[test]
fn Fn() {
	let Normalized = Options {
		Capacity: 0,

		Completion_Capacity: 0,

		Max_In_Flight: 0,

		Timeout: Duration::from_secs(1),

		Ledger: usize::MAX,

		Debounce: Duration::from_millis(1),

		Max_Pending: 0,
	}
	.Normalized();

	assert_eq!(Normalized.Capacity, 1);

	assert_eq!(Normalized.Completion_Capacity, 1);

	assert_eq!(Normalized.Max_In_Flight, 1);

	assert_eq!(Normalized.Ledger, 1024);

	assert_eq!(Normalized.Max_Pending, 1);
}

use std::time::Duration;

use crate::Indexing::Background::ReactorIndexer::View::Options::Struct as Options;
