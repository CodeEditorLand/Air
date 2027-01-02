//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Owner::View::Actor: clone the actor's self-handle, when the runner has started

impl super::super::Struct {
	/// Clone the actor's self-handle, when the runner has started.
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Session::Owner) fn Actor(&self) -> Option<ReactorHandle<Command>> {
		Slot_Lock(&self.Actor_Slot).clone()
	}
}

use ::Reactor::Actor::ReactorHandle;

use crate::Indexing::Background::ReactorIndexer::Protocol::Command::Enum as Command;
use crate::Indexing::Background::ReactorIndexer::Session::Slot_Lock::Fn as Slot_Lock;
