//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Watcher_Slot::ImplDebug: Debug summary of one watcher slot

impl std::fmt::Debug for super::Struct {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Watcher_Slot")
			.field("Is_Open", &self.Is_Open())
			.finish()
	}
}
