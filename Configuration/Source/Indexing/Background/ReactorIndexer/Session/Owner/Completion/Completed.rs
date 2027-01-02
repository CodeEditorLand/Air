//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Completion::Completed: handle Command::Completed and settle the live flight or reject a stale completion

impl super::super::Struct {
	/// Handle `Command::Completed`: settle the live flight or reject a stale
	/// completion without applying it.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Completed(
		&mut self,

		Op: RequestKey,

		Outcome: Operation_Outcome<Report, String>,

		out: &mut Outbox<Event>,
	) {
		let Some(Flight) = self.In_Flight.remove(&Op) else {
			self.Stale_Completion(Op, out);

			return;
		};

		if Flight.Generation != self.Generation {
			for Waiter in Flight.Waiters {
				let _ = Waiter.send(Err(String::from(
					"background indexing job was superseded",
				)));
			}

			self.Stale_Completion(Op, out);

			return;
		}

		self.Settle(Op, Flight, Outcome, out);
	}
}

use ::Reactor::{
	Actor::Outbox,
	Outcome as Operation_Outcome,
	RequestKey,
};

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::Report::Struct as Report,
	Protocol::Event::Enum as Event,
};
