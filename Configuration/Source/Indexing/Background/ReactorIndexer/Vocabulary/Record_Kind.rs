//! # LibraryAir::Indexing::Background::ReactorIndexer::Vocabulary::Record_Kind: closed outcome vocabulary of one ledger record

/// Closed outcome vocabulary of one ledger record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	/// The job returned `Ok(Report)`.
	Completed,

	/// The job returned an error, `Failed` or `Degraded`.
	Failed,

	/// The job was cancelled before settlement while still owned.
	Cancelled,

	/// The job exceeded `Options::Timeout`.
	Timed_Out,

	/// A live flight was superseded by `Stop` or `Shutdown`.
	Invalidated,

	/// A completion arrived for an operation key or generation no longer live.
	Stale,
}
