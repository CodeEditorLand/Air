//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Subscribe: subscribe to the newest published snapshots

impl super::Struct {
	/// Subscribe to the newest published snapshots (coalescing watch).
	pub fn Subscribe(&self) -> tokio::sync::watch::Receiver<Arc<Snapshot>> {
		self.Inner.View.subscribe()
	}
}

use std::sync::Arc;

use crate::Indexing::Background::ReactorIndexer::View::Snapshot::Struct as Snapshot;
