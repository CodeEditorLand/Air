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
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;

/// Counters from one directory scan.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Number of files accepted for indexing.
	pub files_found:u32,

	/// Number of files skipped due to patterns or size.
	pub files_skipped:u32,

	/// Number of errors encountered.
	pub errors:u32,

	/// Total size of accepted files in bytes.
	pub total_size:u64,
}
