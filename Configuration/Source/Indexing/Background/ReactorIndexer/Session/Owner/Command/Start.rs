//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command::Start: handle Command::Start and begin a new run generation

impl super::super::Struct {
	/// Handle `Command::Start`: begin a new run generation.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Start(
		&mut self,

		Settings: Index_Settings,

		Reply: oneshot::Sender<Result<u64, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply
				.send(Err(String::from("background indexer is shut down")));

			return;
		}

		if self.Running {
			let _ = Reply.send(Err(String::from(
				"background indexing is already running",
			)));

			return;
		}

		if self.Starts > 0 {
			self.Counters.Restarts += 1;
		}

		self.Starts += 1;

		self.Generation += 1;

		self.Settings = Settings;

		self.Running = true;

		self.Reset_Pending();

		self.Abort_Timers();

		if self.Settings.Enabled {
			let _ = self.Admit(
				Job::Watch { Paths: self.Settings.Watch_Paths.clone() },
				Vec::new(),
				out,
			);

			self.Schedule_Periodic(Duration::ZERO);
		}

		out.push(Event::Started {
			Generation: self.Generation,
			Enabled: self.Settings.Enabled,
		});

		self.Publish();

		let _ = Reply.send(Ok(self.Generation));
	}
}

use std::time::Duration;

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Protocol::Event::Enum as Event,
	Session::Job::Enum as Job,
	View::Index_Settings::Struct as Index_Settings,
};
