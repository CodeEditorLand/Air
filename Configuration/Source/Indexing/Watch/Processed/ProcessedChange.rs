/// One applied debounced change with its outcome.
#[derive(Debug, Clone)]
pub struct ProcessedProcessedChange {
	/// Path the change belongs to.
	pub path:PathBuf,

	/// Change type that was applied.
	pub change_type:FileChangeType,

	/// Number of later events coalesced into the entry.
	pub suppressed_count:usize,

	/// Whether the index update succeeded.
	pub result:ProcessedChangeResult,
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::ContractFileIndex as FileIndex,
		Watch::Handle::{
			FileChangeType::HandleFileChangeType as FileChangeType,
			ProcessedChangeResult::HandleProcessedChangeResult as ProcessedChangeResult,
		},
	},
	Result,
	dev_log,
};
