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

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex,
	Result,
	dev_log,
};
