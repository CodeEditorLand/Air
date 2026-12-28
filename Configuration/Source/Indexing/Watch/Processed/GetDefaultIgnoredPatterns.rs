/// Return the default ignored-path substrings from
/// `Common::Probe::Ignore::Watch`.
pub fn Fn() -> Vec<String> {

	Common::Probe::Ignore::Watch::Const
		.iter()
		.map(|pattern| (*pattern).to_string())
		.collect()
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex,
	Result,
	dev_log,
};
