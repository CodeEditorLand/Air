//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Watcher_Slot::New: wrap one created watcher

impl super::Struct {
	/// Wrap one created watcher.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) fn New(
		Watcher: notify::RecommendedWatcher,
	) -> Self {
		Self(std::sync::Mutex::new(Some(Watcher)))
	}
}
