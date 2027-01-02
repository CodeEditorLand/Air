//! # LibraryAir::Indexing::Background::ReactorIndexer::Entry::Requested_From: pure truthiness rule for the runtime gate

/// Pure truthiness rule for the runtime gate; `None` keeps the legacy path.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer) fn Fn(
	Value: Option<&str>,
) -> bool {
	Value.is_some_and(|Value| Hosted::Text::Truthy::Fn(Value))
}
