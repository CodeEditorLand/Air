/// Counters from one directory scan.
#[derive(Debug, Clone)]
pub struct ScanScanDirectoryResult {
	/// Number of files accepted for indexing.
	pub files_found:u32,

	/// Number of files skipped due to patterns or size.
	pub files_skipped:u32,

	/// Number of errors encountered.
	pub errors:u32,

	/// Total size of accepted files in bytes.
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
