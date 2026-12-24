use std::{path::PathBuf, sync::Arc, time::Duration};
use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;

/// Counters from one watcher event.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Paths whose update call returned `Ok`.
	pub updated:u32,

	/// Paths removed from the index.
	pub removed:u32,
}
