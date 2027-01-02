//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::View::Snapshot_Counters: counters with the watcher callback's overflow counter folded in

impl super::super::Struct {
	/// Counters with the watcher callback's overflow counter folded in.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Snapshot_Counters(
		&self,
	) -> Counters {
		let mut Counters = self.Counters;

		Counters.Dropped_Observations =
			self.Observation_Overflow.load(Ordering::Relaxed);

		Counters
	}
}

use std::sync::atomic::Ordering;

use crate::Indexing::Background::ReactorIndexer::View::Counters::Struct as Counters;
