//! # LibraryAir::Indexing::Background::ReactorIndexer::View::Options: bounds, debounce window and deadlines of one background indexing owner

/// Bounds, debounce window and deadlines of one background indexing owner.
#[derive(Clone, Debug)]
pub struct Struct {
	/// Bounded command mailbox capacity (clamped `1..=4096`).
	pub Capacity: usize,

	/// Bounded completion mailbox capacity of the forwarding proactor
	/// (clamped `1..=4096`).
	pub Completion_Capacity: usize,

	/// Maximum admitted operations holding an in-flight permit
	/// (clamped `1..=64`; default `MaxWatchProcessors`, five).
	pub Max_In_Flight: usize,

	/// Total deadline of one admitted job (watch setup, single file, batch or
	/// full scan).
	pub Timeout: Duration,

	/// Bounded outcome-ledger capacity (`0..=1024`; zero retains nothing and
	/// counts every record as dropped).
	pub Ledger: usize,

	/// Debounce age cutoff before a coalesced path change becomes ready.
	pub Debounce: Duration,

	/// Maximum distinct paths retained in the pending change map
	/// (clamped `1..=65536`).
	pub Max_Pending: usize,
}

#[path = "Options/Default.rs"]
pub mod Default;

#[path = "Options/Normalized.rs"]
pub mod Normalized;

use std::time::Duration;
