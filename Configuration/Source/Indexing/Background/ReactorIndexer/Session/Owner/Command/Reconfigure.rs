//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Command::Reconfigure: handle Command::Reconfigure and replace settings without advancing the generation

impl super::super::Struct {
	/// Handle `Command::Reconfigure`: replace settings without advancing the
	/// generation.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Reconfigure(
		&mut self,

		Settings: Index_Settings,

		Reply: oneshot::Sender<Result<Index_Settings, String>>,

		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			let _ = Reply
				.send(Err(String::from("background indexer is shut down")));

			return;
		}

		let Previous = self.Settings.clone();

		self.Settings = Settings;

		if self.Running {
			let Paths_Changed =
				Previous.Watch_Paths != self.Settings.Watch_Paths;

			if self.Settings.Enabled {
				if Previous.Update_Interval != self.Settings.Update_Interval
					|| Previous.Enabled != self.Settings.Enabled
				{
					self.Schedule_Periodic(self.Settings.Update_Interval);
				}

				let Watch_In_Flight = self
					.In_Flight
					.values()
					.any(|Flight| matches!(&Flight.Job, Job::Watch { .. }));

				if Paths_Changed || (!self.Watcher_Running && !Watch_In_Flight)
				{
					if Paths_Changed {
						self.Close_Watcher();
					}

					let _ = self.Admit(
						Job::Watch { Paths: self.Settings.Watch_Paths.clone() },
						Vec::new(),
						out,
					);
				}
			} else {
				if let Some(Task) = self.Timers.Periodic.take() {
					Task.abort();
				}

				if let Some(Task) = self.Timers.Debounce.take() {
					Task.abort();
				}

				let Dropped = self.Pending.Pending() as u64;

				self.Reset_Pending();

				self.Counters.Dropped_Changes += Dropped;

				self.Close_Watcher();
			}
		}

		out.push(Event::Reconfigured {
			Generation: self.Generation,
			Enabled: self.Settings.Enabled,
		});

		self.Publish();

		let _ = Reply.send(Ok(self.Settings.clone()));
	}
}

use ::Reactor::Actor::Outbox;
use tokio::sync::oneshot;

use crate::Indexing::Background::ReactorIndexer::{
	Protocol::Event::Enum as Event,
	Session::Job::Enum as Job,
	View::Index_Settings::Struct as Index_Settings,
};
