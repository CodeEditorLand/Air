//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Tick::Periodic_Tick: handle Command::Periodic_Tick, admit one full scan when allowed and arm the next interval

impl super::super::Struct {
	/// Handle `Command::Periodic_Tick`: admit one full scan when enabled,
	/// uncorrupted and idle, then arm the next interval.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Periodic_Tick(
		&mut self,
		Generation: u64,
		out: &mut Outbox<Event>,
	) {
		if self.Closed || !self.Running || Generation != self.Generation {
			return;
		}

		// The firing timer task is finishing; release its handle.
		self.Timers.Periodic = None;

		if !self.Settings.Enabled {
			return;
		}

		if self.Is_Corrupted() {
			self.Counters.Skipped += 1;
		} else if self
			.In_Flight
			.values()
			.any(|Flight| matches!(&Flight.Job, Job::Scan))
		{
			self.Counters.Skipped += 1;
		} else if self.Admit(Job::Scan, Vec::new(), out).is_err() {
			self.Counters.Skipped += 1;
		}

		self.Schedule_Periodic(self.Settings.Update_Interval);

		self.Publish();
	}
}

use ::Reactor::Actor::Outbox;

use crate::Indexing::Background::ReactorIndexer::{
	Protocol::Event::Enum as Event,
	Session::Job::Enum as Job,
};
