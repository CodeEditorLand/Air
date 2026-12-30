impl Struct {

	/// Create an empty handler over the shared bounded debounce coalescer.
	pub fn new() -> Self {
		Self::with_clock(std::sync::Arc::new(Hosted::Time::System_Clock::New()))
	}

	/// Create an empty handler whose coalescer reads the injected clock.
	pub(crate) fn with_clock(
		clock:std::sync::Arc<dyn Hosted::Time::Clock>,
	) -> Self {
		Self {
			pending_changes:std::sync::Mutex::new(
				Hosted::Debounce::Coalescer::With_Clock(
					Hosted::Debounce::Options::New(
						super::Debounce_Cutoff,

						super::Max_Pending,
					),

					clock,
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
