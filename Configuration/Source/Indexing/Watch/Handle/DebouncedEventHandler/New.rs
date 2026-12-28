impl Struct {

	/// Create an empty handler over the shared bounded debounce coalescer.
	pub fn new() -> Self {
		Self {
			pending_changes:std::sync::Mutex::new(
				Hosted::Debounce::Coalescer::New(
					Hosted::Debounce::Options::New(
						super::Debounce_Cutoff,

						super::Max_Pending,
					),
				),
			),
		}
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
