impl Struct {

	/// Return the number of pending changes.
	pub async fn PendingCount(&self) -> usize {
		self.pending_changes.lock().map(|Pending| Pending.len()).unwrap_or(0)
	}
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::Struct as FileIndex,
		Watch::Handle::DebouncedEventHandler::Struct,
	},
	Result,
	dev_log,
};
