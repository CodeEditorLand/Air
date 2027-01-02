//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command::Stop: handle Command::Stop and end the active run generation

impl super::super::Struct {
	/// Handle `Command::Stop`: end the active run generation.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Stop(
		&mut self,

		Reply: oneshot::Sender<Stop_Reply>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply.send(Stop_Reply {
				Generation: self.Generation,
				Cancelled: 0,
				Was_Running: false,
			});

			return;
		}

		let Was_Running = self.Running;

		self.Running = false;

		self.Generation += 1;

		self.Abort_Timers();

		self.Close_Watcher();

		let Dropped = self.Pending.Pending() as u64;

		self.Reset_Pending();

		self.Counters.Dropped_Changes += Dropped;

		let Cancelled = self.Supersede("background indexing stopped");

		out.push(Event::Stopped { Generation: self.Generation, Cancelled });

		self.Publish();

		let _ = Reply.send(Stop_Reply {
			Generation: self.Generation,
			Cancelled,
			Was_Running,
		});
	}
}

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Protocol::Event::Enum as Event,
	Session::Stop_Reply::Struct as Stop_Reply,
};
