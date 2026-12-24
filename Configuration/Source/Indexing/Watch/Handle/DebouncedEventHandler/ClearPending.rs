use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Watch::Handle::DebouncedEventHandler::Struct;

impl Struct {
	/// Remove all pending changes and return how many were removed.
	pub async fn ClearPending(&self) -> usize {
		let Ok(mut Pending) = self.pending_changes.lock() else {
			return 0;
		};

		let count = Pending.len();

		Pending.clear();

		count
	}
}
