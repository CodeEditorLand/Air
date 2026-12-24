/// Counters from a batch update or rebuild.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Files updated or added.
	pub updated_count:u32,

	/// Files removed from the index.
	pub removed_count:u32,

	/// Files whose update failed.
	pub error_count:u32,

	/// Total size in bytes of updated files.
	pub total_size:u64,

	/// Time taken in seconds.
	pub duration_seconds:f64,
}

use std::{path::PathBuf, sync::Arc, time::Duration};
use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
