/// Counters from a validation-and-repair pass.
#[derive(Debug, Clone)]
pub struct WatcherRepairResult {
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
