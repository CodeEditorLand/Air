//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Tick::Debounce_Tick: handle Command::Debounce_Tick, flush aged changes and re-arm when needed

impl super::super::Struct {
	/// Handle `Command::Debounce_Tick`: flush aged changes, then re-arm for the
	/// earliest remaining cutoff when needed.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Debounce_Tick(
		&mut self,
		Generation: u64,
		out: &mut Outbox<Event>,
	) {
		if self.Closed
			|| !self.Running
			|| !self.Settings.Enabled
			|| Generation != self.Generation
			|| self.Is_Corrupted()
		{
			return;
		}

		// The firing timer task is finishing; release its handle before
		// deciding whether a new timer is needed.
		self.Timers.Debounce = None;

		let _ = self.Flush_Pending(false, out);

		self.Arm_Debounce_If_Needed();
	}
}

use ::Reactor::Actor::Outbox;

use crate::Indexing::Background::ReactorIndexer::Protocol::Event::Enum as Event;
