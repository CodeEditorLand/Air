//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::Close_Watcher: take and drop the installed watcher, if any

impl super::Struct {
	/// Take and drop the installed watcher, if any.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Close_Watcher(
		&mut self,
	) {
		if let Some(Slot) = self.Watcher.take() {
			Slot.Close();
		}

		self.Watcher_Running = false;
	}
}
