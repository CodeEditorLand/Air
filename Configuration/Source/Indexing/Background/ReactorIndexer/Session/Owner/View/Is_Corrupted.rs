//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::View::Is_Corrupted: read the context's corruption flag

impl super::super::Struct {
	/// Read the context's corruption flag.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Is_Corrupted(
		&self,
	) -> bool {
		self.Context.corruption_detected.load(Ordering::Acquire)
	}
}

use std::sync::atomic::Ordering;
