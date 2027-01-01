/// Counters from a batch update or rebuild.
#[derive(Debug, Clone)]
pub struct UpdateUpdateBatchResult {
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
