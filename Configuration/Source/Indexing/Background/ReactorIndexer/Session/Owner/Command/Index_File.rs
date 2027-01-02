//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command::Index_File: handle Command::IndexFile, admit, coalesce onto a live flight or refuse

impl super::super::Struct {
	/// Handle `Command::IndexFile`: admit, coalesce onto a live flight for the
	/// same path, or refuse.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Index_File(
		&mut self,

		Path: PathBuf,

		Reply: oneshot::Sender<Result<Report, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = self.Refuse(
				Job_Kind::File,
				String::from("background indexer is shut down"),
				vec![Reply],
				out,
			);

			return;
		}

		if self.Is_Corrupted() {
			let _ = self.Refuse(
				Job_Kind::File,
				String::from("index is marked corrupted"),
				vec![Reply],
				out,
			);

			return;
		}

		let Existing = self.In_Flight.iter().find_map(|(Op, Flight)| {
			match &Flight.Job {
				Job::File { Path: Existing } if Existing == &Path => Some(*Op),

				_ => None,
			}
		});

		if let Some(Op) = Existing {
			if let Some(Flight) = self.In_Flight.get_mut(&Op) {
				Flight.Waiters.push(Reply);
			}

			self.Counters.Coalesced += 1;

			out.push(Event::Coalesced { Op, Job: Job_Kind::File });

			self.Publish();

			return;
		}

		let _ = self.Admit(Job::File { Path }, vec![Reply], out);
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
