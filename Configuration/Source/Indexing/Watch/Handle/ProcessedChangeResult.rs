/// Whether applying a debounced change succeeded.
#[derive(Debug, Clone)]
pub enum Enum {
	/// The index update succeeded.
	Success,

	/// The index update failed.
	Failed,
}

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
