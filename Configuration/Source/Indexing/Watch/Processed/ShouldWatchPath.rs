/// Return `false` when the lossy path string contains any pattern as a
/// substring, else `true`.
pub fn Fn(path:&PathBuf, ignored_patterns:&[String]) -> bool {

	let path_str = path.to_string_lossy();

	// Check against ignore patterns
	for pattern in ignored_patterns {
		if path_str.contains(pattern) {
			return false;
		}
	}

	true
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
