//! # LibraryAir::Indexing::Scan::ScanDirectory::Matches::GetDefaultExcludePatterns: return the default exclude-name list from `Common::Probe::Ignore::Scan`; `ScanDirectory` does not consult it

/// Return the default exclude-name list from `Common::Probe::Ignore::Scan`;
/// `ScanDirectory` does not consult it.
pub fn Fn() -> Vec<String> {
	Common::Probe::Ignore::Scan::Const
		.iter()
		.map(|pattern| (*pattern).to_string())
		.collect()
}

use std::{
	path::Path,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU32, Ordering},
	},
};

use futures::StreamExt;
use tokio::sync::Semaphore;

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
