use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Watch::Handle::FileChangeType::Enum as FileChangeType;
use crate::Indexing::Watch::Handle::ProcessedChangeResult::Enum as ProcessedChangeResult;

/// One applied debounced change with its outcome.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Path the change belongs to.
	pub path:PathBuf,

	/// Change type that was applied.
	pub change_type:FileChangeType,

	/// Number of later events coalesced into the entry.
	pub suppressed_count:usize,

	/// Whether the index update succeeded.
	pub result:ProcessedChangeResult,
}
