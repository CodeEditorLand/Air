/// Counters from a validation-and-repair pass.
#[derive(Debug, Clone)]
pub struct Struct {
	/// One when consistency validation reported an error, else zero.
	pub repaired_files:u32,

	/// Empty index entries removed.
	pub removed_orphans:u32,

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
