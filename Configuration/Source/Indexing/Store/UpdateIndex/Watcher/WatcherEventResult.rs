/// Counters from one watcher event.
#[derive(Debug, Clone)]
pub struct WatcherWatcherEventResult {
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
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::{
		FileIndex::{ContractFileIndex as FileIndexBody, FileIndexRow as FileIndex},
		FileMetadata::{ContractFileMetadata as FileMetadataBody, FileMetadataRow as FileMetadata},
	},
	Result,
	dev_log,
};
