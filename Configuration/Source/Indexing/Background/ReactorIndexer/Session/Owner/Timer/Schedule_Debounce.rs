//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Timer::Schedule_Debounce: arm or re-arm the single debounce timer for the current generation

impl super::super::Struct {
	/// Arm (or re-arm) the single debounce timer for the current generation.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Schedule_Debounce(
		&mut self,
		Delay: Duration,
	) {
		if let Some(Task) = self.Timers.Debounce.take() {
			Task.abort();
		}

		if !self.Running || self.Closed {
			return;
		}

		let Some(Actor) = self.Actor() else {
			return;
		};

		let Generation = self.Generation;

		let Ok(Task) = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				tokio::time::sleep(Delay).await;

				let _ = Actor.send(Command::Debounce_Tick { Generation }).await;
			},
		) else {
			return;
		};

		self.Timers.Debounce = Some(Task);
	}
}

use std::time::Duration;

use crate::Indexing::Background::ReactorIndexer::Protocol::Command::Enum as Command;
