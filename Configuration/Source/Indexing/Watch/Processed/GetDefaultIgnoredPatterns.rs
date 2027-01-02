//! # LibraryAir::Indexing::Watch::Processed::GetDefaultIgnoredPatterns: return the default ignored-path substrings from `Common::Probe::Ignore::Watch`

/// Return the default ignored-path substrings from
/// `Common::Probe::Ignore::Watch`.
pub fn Fn() -> Vec<String> {
	Common::Probe::Ignore::Watch::Const
		.iter()
		.map(|pattern| (*pattern).to_string())
		.collect()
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
