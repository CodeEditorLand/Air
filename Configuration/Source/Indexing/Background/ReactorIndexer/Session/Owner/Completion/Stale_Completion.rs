//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Completion::Stale_Completion: record a completion that no live flight or generation owns

impl super::super::Struct {
	/// Record a completion that no live flight (or no live generation) owns.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Stale_Completion(
		&mut self,
		Op: RequestKey,
		out: &mut Outbox<Event>,
	) {
		self.Counters.Stale += 1;

		self.Record(Record {
			Op,
			Kind: Record_Kind::Stale,
			Job: None,
			Generation: self.Generation,
			Files_Indexed: 0,
			Failures: 0,
			Message: Some(String::from(
				"completion for a stale or unknown operation",
			)),
		});

		out.push(Event::Stale { Op });

		self.Publish();
	}
}

use ::Reactor::{Actor::Outbox, RequestKey};

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::Record::Struct as Record,
	Protocol::Event::Enum as Event,
	Vocabulary::Record_Kind::Enum as Record_Kind,
};
