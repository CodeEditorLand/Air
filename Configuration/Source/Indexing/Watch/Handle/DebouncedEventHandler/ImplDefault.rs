impl Default for Struct {

	fn default() -> Self { Self::new() }
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::Struct as FileIndex,
		Watch::Handle::DebouncedEventHandler::{
			Struct as DebouncedEventHandler,
			Struct,
		},
	},
	Result,
	dev_log,
};
