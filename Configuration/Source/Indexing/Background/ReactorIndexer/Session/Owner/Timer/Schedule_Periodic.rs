//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Timer::Schedule_Periodic: arm or re-arm the single periodic scan timer for the current generation

impl super::super::Struct {
	/// Arm (or re-arm) the single periodic scan timer for the current
	/// generation.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Schedule_Periodic(
		&mut self,
		Delay: Duration,
	) {
		if let Some(Task) = self.Timers.Periodic.take() {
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

				let _ = Actor.send(Command::Periodic_Tick { Generation }).await;
			},
		) else {
			return;
		};

		self.Timers.Periodic = Some(Task);
	}
}

use std::time::Duration;

use crate::Indexing::Background::ReactorIndexer::Protocol::Command::Enum as Command;
