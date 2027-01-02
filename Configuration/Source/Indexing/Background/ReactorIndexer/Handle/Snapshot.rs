//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Snapshot: the newest published snapshot

impl super::Struct {
	/// The newest published snapshot (lock-free, never awaits).
	pub fn Snapshot(&self) -> Snapshot { (**self.Inner.View.borrow()).clone() }
}

use crate::Indexing::Background::ReactorIndexer::View::Snapshot::Struct as Snapshot;
