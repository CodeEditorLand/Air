//! # LibraryAir::Indexing::Background::ReactorIndexer::Outcome::Record: one bounded outcome-ledger row

/// One bounded outcome-ledger row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Generational key of the settled operation.
	pub Op: RequestKey,

	/// Closed outcome kind.
	pub Kind: Record_Kind,

	/// Job kind, when known (`None` for a stale completion with no flight).
	pub Job: Option<Job_Kind>,

	/// Session generation the operation was admitted under (current generation
	/// for stale rows).
	pub Generation: u64,

	/// Files indexed or confirmed by the settled job.
	pub Files_Indexed: usize,

	/// Per-file failures reported by the settled job.
	pub Failures: usize,

	/// Error, cancellation, timeout, invalidation or stale message.
	pub Message: Option<String>,
}

use ::Reactor::RequestKey;

use crate::Indexing::Background::ReactorIndexer::Vocabulary::{
	Job_Kind::Enum as Job_Kind,
	Record_Kind::Enum as Record_Kind,
};
