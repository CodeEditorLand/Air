//! # LibraryAir::Indexing::Background::ReactorIndexer::View::Counters: lifecycle counters of one owner read into an immutable snapshot

/// Lifecycle counters of one owner, read into an immutable `Snapshot`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// Operations admitted to `Operations` (one per watch/file/batch/scan
	/// job).
	pub Submitted: u64,

	/// Duplicate `IndexFile` requests coalesced onto a live flight.
	pub Coalesced: u64,

	/// Jobs settled with `Ok(Report)`.
	pub Completed: u64,

	/// Jobs settled with an error, `Failed` or `Degraded`.
	pub Failed: u64,

	/// Jobs settled `Cancelled` while still owned by the current generation.
	pub Cancelled: u64,

	/// Jobs settled `TimedOut`.
	pub Timed_Out: u64,

	/// Admissions refused because the in-flight bound was reached, the index
	/// is corrupted or the owner is shut down.
	pub Rejected: u64,

	/// Completions ignored because their operation key or generation was no
	/// longer live.
	pub Stale: u64,

	/// In-flight flights superseded by `Stop` or `Shutdown`.
	pub Invalidated: u64,

	/// Periodic ticks skipped because indexing is disabled, the index is
	/// corrupted, a scan is already in flight or every permit was taken.
	pub Skipped: u64,

	/// Files successfully indexed or confirmed across completed
	/// batch/file/scan jobs.
	pub Files_Indexed: u64,

	/// Per-file failures reported by completed batch/file/scan jobs.
	pub Files_Failed: u64,

	/// Coalesced path changes dropped because the pending map was full or the
	/// run stopped before they were admitted.
	pub Dropped_Changes: u64,

	/// Watcher observations dropped because the command mailbox was full.
	pub Dropped_Observations: u64,

	/// `Start` calls after the first.
	pub Restarts: u64,
}
