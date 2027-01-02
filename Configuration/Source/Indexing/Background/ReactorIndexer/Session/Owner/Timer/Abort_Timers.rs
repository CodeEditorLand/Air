//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Timer::Abort_Timers: abort both owned timers

impl super::super::Struct {
	/// Abort both owned timers.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Abort_Timers(
		&mut self,
	) {
		if let Some(Task) = self.Timers.Debounce.take() {
			Task.abort();
		}

		if let Some(Task) = self.Timers.Periodic.take() {
			Task.abort();
		}
	}
}
