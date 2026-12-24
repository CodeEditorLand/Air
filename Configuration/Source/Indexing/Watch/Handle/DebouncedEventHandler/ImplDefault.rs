use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Watch::Handle::DebouncedEventHandler::Struct as DebouncedEventHandler;
use crate::Indexing::Watch::Handle::DebouncedEventHandler::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
