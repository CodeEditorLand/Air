//! # LibraryAir::Indexing::Background::ReactorIndexer::Outcome::Report: result of one admitted job

/// Result of one admitted job (`T` of `Operations<Report, String>`).
#[derive(Clone)]
pub struct Struct {
	/// Job kind that produced this report.
	pub Kind: Job_Kind,

	/// Generation the job was admitted under.
	pub Generation: u64,

	/// Files indexed or confirmed.
	pub Files_Indexed: usize,

	/// Files removed from the index (missing files in a batch).
	pub Files_Removed: usize,

	/// Per-file failures reported by the job.
	pub Failures: usize,

	/// Paths the watcher registered (watch jobs).
	pub Watched_Paths: usize,

	/// Paths the watcher skipped as missing or invalid (watch jobs).
	pub Skipped_Paths: usize,

	/// Live watcher produced by a watch job; installed by the owner only when
	/// the job's generation and paths are still current.
	pub Watcher: Option<Arc<Watcher_Slot>>,
}

#[path = "Report/Empty.rs"]
pub mod Empty;

#[path = "Report/ImplDebug.rs"]
pub mod ImplDebug;

use std::sync::Arc;

use crate::Indexing::Background::ReactorIndexer::Session::Watcher_Slot::Struct as Watcher_Slot;
use crate::Indexing::Background::ReactorIndexer::Vocabulary::Job_Kind::Enum as Job_Kind;
