//! # LibraryAir::Indexing::Watch::Handle::DebouncedEventHandler::ClearPending: flush all pending changes from the shared coalescer and return how many were removed

impl HandleDebouncedEventHandler {
	/// Flush all pending changes from the shared coalescer and return how many
	/// were removed.
	pub async fn ClearPending(&self) -> usize {
		let Ok(mut Pending) = self.pending_changes.lock() else {
			return 0;
		};

		Pending.Flush().len()
	}
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch::Handle::DebouncedEventHandler::HandleDebouncedEventHandler,
	},
	Result,
	dev_log,
};
