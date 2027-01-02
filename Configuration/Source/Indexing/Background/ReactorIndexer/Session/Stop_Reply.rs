//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Stop_Reply: reply to Stop and Shutdown

/// Reply to `Stop` and `Shutdown`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Generation after the transition.
	pub Generation: u64,

	/// Flights superseded by the transition.
	pub Cancelled: usize,

	/// Whether a run generation was active before the transition.
	pub Was_Running: bool,
}
