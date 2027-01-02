//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Flight: one in-flight job plus every caller coalesced onto it

/// One in-flight job plus every caller coalesced onto it.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer) struct Struct {
	/// Generation the job was admitted under.
	pub(super) Generation: u64,

	/// Job payload (path list, single path, watch paths or scan).
	pub(super) Job: Job,

	/// Callers awaiting settlement.
	pub(super) Waiters: Vec<oneshot::Sender<Result<Report, String>>>,
}

use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::Outcome::Report::Struct as Report;
use crate::Indexing::Background::ReactorIndexer::Session::Job::Enum as Job;
