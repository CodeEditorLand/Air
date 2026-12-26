/// Counters from one watcher event.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Paths whose update call returned `Ok`.
	pub updated:u32,

	/// Paths removed from the index.
	pub removed:u32,
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use futures::StreamExt;

use tokio::{sync::Semaphore, time::Instant};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::State::CreateState::Contract::{
		FileIndex::Struct as FileIndex,
		FileMetadata::Struct as FileMetadata,
	},
	Result,
	dev_log,
};
