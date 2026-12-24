/// Pending change state for one path.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Path the change belongs to.
	pub path:PathBuf,

	/// Highest-precedence change type seen since the entry was created.
	pub change_type:FileChangeType,

	/// Time of the most recent change event.
	pub last_seen:std::time::Instant,

	/// Number of later events coalesced into this entry.
	pub suppressed_count:usize,
}

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Watch::Handle::FileChangeType::Enum as FileChangeType;
