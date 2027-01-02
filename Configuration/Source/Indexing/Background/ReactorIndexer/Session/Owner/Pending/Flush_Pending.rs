//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Pending::Flush_Pending: admit aged (or when forced all) pending changes as one batch

impl super::super::Struct {
	/// Admit aged (or, when `Force`, all) pending changes as one batch. Returns
	/// whether a batch was admitted; a capacity refusal re-submits every ready
	/// entry so it is kept for a later retry.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Flush_Pending(
		&mut self,
		Force: bool,
		out: &mut Outbox<Event>,
	) -> bool {
		if !self.Running
			|| self.Closed
			|| !self.Settings.Enabled
			|| self.Is_Corrupted()
		{
			return false;
		}

		let Ready: Vec<(PathBuf, FileChangeType)> = if Force {
			self.Pending.Flush()
		} else {
			let Generation = self.Pending.Generation();

			match self.Pending.Tick(Generation) {
				Hosted::Debounce::Tick_Outcome::Ready { Entries } => Entries,

				_ => Vec::new(),
			}
		};

		if Ready.is_empty() {
			return false;
		}

		let Paths: Vec<PathBuf> =
			Ready.iter().map(|(Path, _)| Path.clone()).collect();

		if self.Admit(Job::Batch { Paths }, Vec::new(), out).is_err() {
			let Now = self.Pending.Uptime();

			let Aged_At = if Force {
				Now
			} else {
				Now.checked_sub(self.Options.Debounce).unwrap_or(Now)
			};

			for (Path, Change) in Ready {
				let _ = self.Pending.Submit_At(Path, Change, Aged_At);
			}

			return false;
		}

		self.Publish();

		true
	}
}

use std::path::PathBuf;

use ::Reactor::Actor::Outbox;

use crate::Indexing::{
	Background::ReactorIndexer::{
		Protocol::Event::Enum as Event,
		Session::Job::Enum as Job,
	},
	Watch::Handle::FileChangeType::HandleFileChangeType as FileChangeType,
};
