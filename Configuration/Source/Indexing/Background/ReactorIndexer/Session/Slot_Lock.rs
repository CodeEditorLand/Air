//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Slot_Lock: poison-tolerant lock of the shared actor-handle slot

/// Lock the actor slot, recovering a poisoned guard instead of panicking.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer) fn Fn(
	Slot: &Mutex<Option<ReactorHandle<Command>>>,
) -> std::sync::MutexGuard<'_, Option<ReactorHandle<Command>>> {
	Slot.lock().unwrap_or_else(|Each| Each.into_inner())
}

use std::sync::Mutex;

use ::Reactor::Actor::ReactorHandle;

use crate::Indexing::Background::ReactorIndexer::Protocol::Command::Enum as Command;
