/// Counts from one directory walk.
#[derive(Debug, Clone)]
pub struct Struct {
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
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
