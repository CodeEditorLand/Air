//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Watcher_Slot::Is_Open: whether the watcher is still stored

impl super::Struct {
	/// Whether the watcher is still stored.
	pub(super) fn Is_Open(&self) -> bool {
		match self.0.lock() {
			Ok(Guard) => Guard.is_some(),

			Err(_) => false,
		}
	}
}
