//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::RequestedFollowsTruthyEnvironmentGate: the runtime gate is off without an explicit truthy environment value

/// The runtime gate is off without an explicit truthy environment value,
/// so base profiles and feature-only test runs keep the legacy path.
#[test]
fn Fn() {
	assert!(!Requested_From(None));

	assert!(!Requested_From(Some("")));

	assert!(!Requested_From(Some("0")));

	assert!(!Requested_From(Some("false")));

	assert!(Requested_From(Some("1")));

	assert!(Requested_From(Some("true")));
}

use crate::Indexing::Background::ReactorIndexer::Entry::Requested_From::Fn as Requested_From;
