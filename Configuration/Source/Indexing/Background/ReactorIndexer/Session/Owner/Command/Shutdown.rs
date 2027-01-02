//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command::Shutdown: handle Command::Shutdown and perform the terminal graceful transition

impl super::super::Struct {
	/// Handle `Command::Shutdown`: terminal graceful transition.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Shutdown(
		&mut self,

		Reply: Option<oneshot::Sender<Stop_Reply>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			if let Some(Reply) = Reply {
				let _ = Reply.send(Stop_Reply {
					Generation: self.Generation,
					Cancelled: 0,
					Was_Running: false,
				});
			}

			return;
		}

		let Was_Running = self.Running;

		self.Closed = true;

		self.Running = false;

		self.Generation += 1;

		self.Abort_Timers();

		self.Close_Watcher();

		let Dropped = self.Pending.Pending() as u64;

		self.Reset_Pending();

		self.Counters.Dropped_Changes += Dropped;

		let Cancelled = self.Supersede("background indexer is shutting down");

		// Drop the runtime handle and the forwarding proactor so the
		// completion mailbox closes and the forward task ends.
		self.Operations.take();

		if let Some(Task) = self.Forward_Task.take() {
			Task.abort();
		}

		// Release the stored self-handle clone so the runner ends once every
		// external handle is gone.
		let Own = Slot_Lock(&self.Actor_Slot).take();

		drop(Own);

		out.push(Event::Shutdown { Generation: self.Generation, Cancelled });

		self.Publish();

		if let Some(Reply) = Reply {
			let _ = Reply.send(Stop_Reply {
				Generation: self.Generation,
				Cancelled,
				Was_Running,
			});
		}
	}
}

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Protocol::Event::Enum as Event,
	Session::{
		Slot_Lock::Fn as Slot_Lock,
		Stop_Reply::Struct as Stop_Reply,
	},
};
