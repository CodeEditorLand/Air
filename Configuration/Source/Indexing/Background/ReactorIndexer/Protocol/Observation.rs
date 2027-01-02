//! # LibraryAir::Indexing::Background::ReactorIndexer::Protocol::Observation: one filesystem change observed by the watcher callback

/// One filesystem change observed by the watcher callback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// The changed path.
	pub Path: PathBuf,

	/// The coalesced change kind for that path.
	pub Change: FileChangeType,
}

use std::path::PathBuf;

use crate::Indexing::Watch::Handle::FileChangeType::HandleFileChangeType as FileChangeType;
