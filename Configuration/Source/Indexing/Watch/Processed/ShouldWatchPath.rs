//! # LibraryAir::Indexing::Watch::Processed::ShouldWatchPath: return `false` when the lossy path string contains any pattern as a substring, else `true`

/// Return `false` when the lossy path string contains any pattern as a
/// substring, else `true`.
pub fn Fn(path: &PathBuf, ignored_patterns: &[String]) -> bool {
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

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
