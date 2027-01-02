//! # LibraryAir::Indexing::Watch::Handle::DebouncedEventHandler::PendingCount: return the number of pending changes

impl HandleDebouncedEventHandler {
	/// Return the number of pending changes.
	pub async fn PendingCount(&self) -> usize {
		self.pending_changes
			.lock()
			.map(|Pending| Pending.Pending())
			.unwrap_or(0)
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
