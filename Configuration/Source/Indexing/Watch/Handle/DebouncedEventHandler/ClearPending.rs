impl Struct {

	/// Flush all pending changes from the shared coalescer and return how many
	/// were removed.
	pub async fn ClearPending(&self) -> usize {
		let Ok(mut Pending) = self.pending_changes.lock() else {
			return 0;
		};

		Pending.Flush(std::time::Instant::now()).len()
	}
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::Struct as FileIndex,
		Watch::Handle::DebouncedEventHandler::Struct,
	},
	Result,
	dev_log,
};
