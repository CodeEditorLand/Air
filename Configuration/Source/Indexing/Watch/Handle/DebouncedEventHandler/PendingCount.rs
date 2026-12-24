impl Struct {
	/// Return the number of pending changes.
	pub async fn PendingCount(&self) -> usize {
		self.pending_changes.lock().map(|Pending| Pending.len()).unwrap_or(0)
	}
}

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Watch::Handle::DebouncedEventHandler::Struct;
