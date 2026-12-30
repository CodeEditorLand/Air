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
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex,
	Result,
	dev_log,
};
