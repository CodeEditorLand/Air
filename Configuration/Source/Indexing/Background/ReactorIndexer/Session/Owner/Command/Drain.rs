//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command::Drain: handle Command::Drain and flush every pending change now

impl super::super::Struct {
	/// Handle `Command::Drain`: flush every pending change now and await the
	/// batch report through the caller's waiter.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Drain(
		&mut self,

		Reply: oneshot::Sender<Result<Report, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply
				.send(Err(String::from("background indexer is shut down")));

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

		let Ready_Entries: Vec<(PathBuf, FileChangeType)> =
			self.Pending.Flush();

		let Ready: Vec<PathBuf> =
			Ready_Entries.iter().map(|(Path, _)| Path.clone()).collect();

		if Ready.is_empty() {
			let _ =
				Reply.send(Ok(Report::Empty(Job_Kind::Batch, self.Generation)));

			return;
		}

		match self.Admit(Job::Batch { Paths: Ready.clone() }, vec![Reply], out)
		{
			Ok(_) => {
				self.Publish();
			},

			// The refusal already replied; pending entries stay for a later
			// flush.
			Err(_) => {
				let Now = self.Pending.Uptime();

				for (Path, Change) in Ready_Entries {
					let _ = self.Pending.Submit_At(Path, Change, Now);
				}
			},
		}
	}
}

use std::path::PathBuf;

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Indexing::{
	Background::ReactorIndexer::{
		Outcome::Report::Struct as Report,
		Protocol::Event::Enum as Event,
		Session::Job::Enum as Job,
		Vocabulary::Job_Kind::Enum as Job_Kind,
	},
	Watch::Handle::FileChangeType::HandleFileChangeType as FileChangeType,
};
