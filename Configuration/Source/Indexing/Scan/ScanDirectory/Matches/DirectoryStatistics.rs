/// Counts from one directory walk.
#[derive(Debug, Clone)]
pub struct MatchesDirectoryStatistics {
	/// Number of regular files encountered.
	pub file_count:u64,

	/// Number of directories encountered.
	pub directory_count:u64,

	/// Number of entries whose path has a component starting with `.`.
	pub hidden_count:u64,

	/// Total size of regular files in bytes.
	pub total_size:u64,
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
	Indexing::State::CreateState::Contract::FileIndex::ContractFileIndex as FileIndex,
	Result,
	dev_log,
};
