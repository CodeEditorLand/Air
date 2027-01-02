//! # LibraryAir::Indexing::Watch::Handle::FileChangeType: kind of change recorded for a path, ordered `Created < Modified < Removed`

#[path = "FileChangeType/Max.rs"]
pub mod Max;

/// Kind of change recorded for a path, ordered `Created < Modified <
/// Removed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HandleFileChangeType {
	/// The path was created.
	Created,

	/// The path was modified.
	Modified,

	/// The path was removed.
	Removed,
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
