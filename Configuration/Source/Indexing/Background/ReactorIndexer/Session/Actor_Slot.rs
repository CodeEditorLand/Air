//! # LibraryAir::Indexing::Background::ReactorIndexer::Session::Actor_Slot: shared actor-handle slot used by startup, shutdown and the watcher callback

/// Shared slot holding the actor handle once the actor has spawned.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer) type Type =
	Arc<Mutex<Option<ReactorHandle<Command>>>>;

use std::sync::{Arc, Mutex};

use ::Reactor::Actor::ReactorHandle;

use crate::Indexing::Background::ReactorIndexer::Protocol::Command::Enum as Command;
