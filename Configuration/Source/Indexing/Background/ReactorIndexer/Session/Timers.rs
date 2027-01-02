//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Timers: timers owned by the actor and aborted on stop, shutdown or reschedule

/// Timers owned by the actor and aborted on stop, shutdown or reschedule.
#[derive(Default)]
pub(in crate::Indexing::Runtime::Background::ReactorIndexer) struct Struct {
	/// Debounce timer for the pending change map.
	pub(super) Debounce: Option<tokio::task::JoinHandle<()>>,

	/// Periodic scan timer.
	pub(super) Periodic: Option<tokio::task::JoinHandle<()>>,
}
