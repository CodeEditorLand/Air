//! # LibraryAir::Indexing::Watch::Handle::ProcessedChangeResult: whether applying a debounced change succeeded

/// Whether applying a debounced change succeeded.
#[derive(Debug, Clone)]
pub enum HandleProcessedChangeResult {
	/// The index update succeeded.
	Success,

	/// The index update failed.
	Failed,
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
