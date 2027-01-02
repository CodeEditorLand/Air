//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command::Index_Batch: handle Command::IndexBatch and admit or refuse one explicit batch

impl super::super::Struct {
	/// Handle `Command::IndexBatch`: admit or refuse one explicit batch.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Index_Batch(
		&mut self,

		Paths: Vec<PathBuf>,

		Reply: oneshot::Sender<Result<Report, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = self.Refuse(
				Job_Kind::Batch,
				String::from("background indexer is shut down"),
				vec![Reply],
				out,
			);

			return;
		}

		if self.Is_Corrupted() {
			let _ = self.Refuse(
				Job_Kind::Batch,
				String::from("index is marked corrupted"),
				vec![Reply],
				out,
			);

			return;
		}

		let _ = self.Admit(Job::Batch { Paths }, vec![Reply], out);
	}
}

use std::path::PathBuf;

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Outcome::Report::Struct as Report,
	Protocol::Event::Enum as Event,
	Session::Job::Enum as Job,
	Vocabulary::Job_Kind::Enum as Job_Kind,
};
