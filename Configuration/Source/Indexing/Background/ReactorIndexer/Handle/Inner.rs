//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle::Inner: actor port and published view shared by handle clones

pub(in crate::Indexing::Runtime::Background::ReactorIndexer) struct Struct {
	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) Actor: ReactorHandle<Command>,

	pub(in crate::Indexing::Runtime::Background::ReactorIndexer) View: Latest<Arc<Snapshot>>,
}

#[path = "Inner/ImplDrop.rs"]
pub mod ImplDrop;

use std::sync::Arc;

use ::Reactor::{
	Actor::ReactorHandle,
	Latest,
};

use crate::Indexing::Background::ReactorIndexer::{
	Protocol::Command::Enum as Command,
	View::Snapshot::Struct as Snapshot,
};
