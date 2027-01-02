//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::View::Publish: publish a fresh immutable view after every state transition

impl super::super::Struct {
	/// Publish a fresh immutable view after every state transition.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Publish(
		&self,
	) {
		let Snapshot = Snapshot {
			Generation: self.Generation,

			Running: self.Running,

			Closed: self.Closed,

			Enabled: self.Settings.Enabled,

			Watcher_Running: self.Watcher_Running,

			Periodic_Active: self.Timers.Periodic.is_some(),

			In_Flight: self.In_Flight.len(),

			Max_In_Flight: self.Options.Max_In_Flight,

			Pending_Changes: self.Pending.Pending(),

			Is_Corrupted: self.Is_Corrupted(),

			Settings: self.Settings.clone(),

			Counters: self.Snapshot_Counters(),

			Ledger: self.Ledger.iter().cloned().collect(),

			Ledger_Dropped: self.Ledger.dropped(),

			Runtime: self.Operations.as_ref().map(|Each| Each.metrics()),
		};

		self.View.publish(Arc::new(Snapshot));
	}
}

use std::sync::Arc;

use crate::Indexing::Background::ReactorIndexer::View::Snapshot::Struct as Snapshot;
