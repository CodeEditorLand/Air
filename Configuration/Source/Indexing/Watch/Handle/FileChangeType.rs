use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;

#[path = "FileChangeType/Max.rs"]
pub mod Max;

/// Kind of change recorded for a path, ordered `Created < Modified <
/// Removed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Enum {
	/// The path was created.
	Created,

	/// The path was modified.
	Modified,

	/// The path was removed.
	Removed,
}
