//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::IsClosed: whether the command port refuses new requests

impl super::Struct {
	/// Whether the command port refuses new requests.
	pub fn is_closed(&self) -> bool { self.Inner.Actor.is_closed() }
}
