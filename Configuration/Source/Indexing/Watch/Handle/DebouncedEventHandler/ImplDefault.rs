//! # LibraryAir::Indexing::Watch::Handle::DebouncedEventHandler::ImplDefault: `Default` for `DebouncedEventHandler`

impl Default for HandleDebouncedEventHandler {
	fn default() -> Self { Self::new() }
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
		Watch::Handle::DebouncedEventHandler::{
			HandleDebouncedEventHandler as DebouncedEventHandler,
			HandleDebouncedEventHandler,
		},
	},
	Result,
	dev_log,
};
