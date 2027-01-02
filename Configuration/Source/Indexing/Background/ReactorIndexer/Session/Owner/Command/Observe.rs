//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command::Observe: handle Command::Observe, coalesce watcher changes into the bounded pending map and arm the debounce timer

impl super::super::Struct {
	/// Handle `Command::Observe`: coalesce watcher changes into the bounded
	/// pending map and arm the debounce timer.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Observe(
		&mut self,
		Changes: Vec<Observation>,
	) {
		if !self.Running
			|| self.Closed
			|| !self.Settings.Enabled
			|| self.Is_Corrupted()
		{
			return;
		}

		let mut Accepted = false;

		for Observation { Path, Change } in Changes {
			let Merged = self
				.Pending
				.Get(&Path)
				.map_or(Change, |Existing| Existing.max(Change));

			match self.Pending.Submit(Path, Merged) {
				Hosted::Debounce::Submit_Outcome::Accepted
				| Hosted::Debounce::Submit_Outcome::Coalesced => {
					Accepted = true;
				},

				Hosted::Debounce::Submit_Outcome::Full => {
					self.Counters.Dropped_Changes += 1;
				},

				Hosted::Debounce::Submit_Outcome::Closed => {},
			}
		}

		if Accepted {
			self.Arm_Debounce_If_Needed();

			self.Publish();
		}
	}
}

use crate::Indexing::Background::ReactorIndexer::Protocol::Observation::Struct as Observation;
