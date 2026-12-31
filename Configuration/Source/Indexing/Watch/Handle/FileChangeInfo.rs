/// Pending change state for one path.
#[derive(Debug, Clone)]
pub struct HandleFileChangeInfo {
	/// Path the change belongs to.
	pub path:PathBuf,

	/// Highest-precedence change type seen since the entry was created.
	pub change_type:FileChangeType,

	/// Monotonic uptime of the most recent change event.
	pub last_seen:std::time::Duration,

	/// Number of later events coalesced into this entry.
	pub suppressed_count:usize,
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::ContractFileIndex as FileIndex,
		Watch::Handle::FileChangeType::HandleFileChangeType as FileChangeType,
	},
	Result,
	dev_log,
};
