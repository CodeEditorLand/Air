impl Struct {

	/// Create an empty handler.
	pub fn new() -> Self {
		Self { pending_changes:std::sync::Mutex::new(BBTreeMap::new()) }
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
