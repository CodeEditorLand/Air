//! # LibraryAir::Indexing::Background::ReactorIndexer::View::Snapshot: immutable point-in-time view published through Latest

/// Immutable point-in-time view published through `Latest`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Current generation (advanced by every `Start`, `Stop` and `Shutdown`).
	pub Generation: u64,

	/// Whether a run generation is active (even when disabled by settings).
	pub Running: bool,

	/// Whether the owner reached its terminal shutdown.
	pub Closed: bool,

	/// Whether the effective settings enable watching and periodic scanning.
	pub Enabled: bool,

	/// Whether the watcher operation installed a live watcher.
	pub Watcher_Running: bool,

	/// Whether an owned periodic timer is armed.
	pub Periodic_Active: bool,

	/// Number of live flights.
	pub In_Flight: usize,

	/// Configured maximum number of live operations.
	pub Max_In_Flight: usize,

	/// Number of coalesced paths waiting in the pending change map.
	pub Pending_Changes: usize,

	/// Current value of the context's corruption flag.
	pub Is_Corrupted: bool,

	/// Effective settings captured from the last `Start`/`Reconfigure`.
	pub Settings: Index_Settings,

	/// Lifecycle counters.
	pub Counters: Counters,

	/// Retained ledger rows, oldest first.
	pub Ledger: Vec<Record>,

	/// Cumulative ledger evictions.
	pub Ledger_Dropped: u64,

	/// `Operations::metrics()` while the runtime is alive; `None` after
	/// shutdown.
	pub Runtime: Option<::Reactor::MetricsSnapshot>,
}

use crate::Indexing::Background::ReactorIndexer::Outcome::Record::Struct as Record;
use crate::Indexing::Background::ReactorIndexer::View::{
	Counters::Struct as Counters,
	Index_Settings::Struct as Index_Settings,
};
