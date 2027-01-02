//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Inner::ImplDrop: drop the last handle with a best-effort shutdown

impl Drop for super::Struct {
	fn drop(&mut self) {
		if self.Actor.is_closed() {
			return;
		}

		if Hosted::Execution::Runtime::Available() {
			let Actor = self.Actor.clone();

			let _ = Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let _ = Actor.send(Command::Shutdown { Reply: None }).await;
				},
			);
		} else {
			let _ = self.Actor.try_send(Command::Shutdown { Reply: None });
		}
	}
}

use crate::Indexing::Background::ReactorIndexer::Protocol::Command::Enum as Command;
