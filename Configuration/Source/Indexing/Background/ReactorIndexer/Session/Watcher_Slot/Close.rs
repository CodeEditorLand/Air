//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Watcher_Slot::Close: take and drop the stored watcher

impl super::Struct {
	/// Take and drop the stored watcher, ending its watch registrations.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) fn Close(
		&self,
	) {
		let mut Guard =
			self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);

		let _ = Guard.take();
	}
}
