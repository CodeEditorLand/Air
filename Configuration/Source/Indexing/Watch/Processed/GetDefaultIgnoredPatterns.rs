use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;

/// Return the default ignored-path substrings from
/// `Common::Probe::Ignore::Watch`.
pub fn Fn() -> Vec<String> {
	Common::Probe::Ignore::Watch::Const
		.iter()
		.map(|pattern| (*pattern).to_string())
		.collect()
}
