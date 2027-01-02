//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Admission::Refuse: refuse one admission, count it, publish, record the event and reply to every waiter

impl super::super::Struct {
	/// Refuse one admission: count, publish, record the event and reply to
	/// every waiter with the same message.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Refuse(
		&mut self,

		Kind: Job_Kind,

		Message: String,

		Waiters: Vec<oneshot::Sender<Result<Report, String>>>,

		out: &mut Outbox<Event>,
	) -> String {
		self.Counters.Rejected += 1;

		out.push(Event::Rejected { Job: Kind, Generation: self.Generation });

		self.Publish();

		for Waiter in Waiters {
			let _ = Waiter.send(Err(Message.clone()));
		}

		Message
	}
}

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::Report::Struct as Report,
	Protocol::Event::Enum as Event,
	Vocabulary::Job_Kind::Enum as Job_Kind,
};
