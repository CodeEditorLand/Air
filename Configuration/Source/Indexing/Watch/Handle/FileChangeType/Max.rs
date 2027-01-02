//! # LibraryAir::Indexing::Watch::Handle::FileChangeType::Max: return the higher-precedence change type: `Removed` over `Modified` over `Created`

impl HandleFileChangeType {
	/// Return the higher-precedence change type: `Removed` over `Modified`
	/// over `Created`.
	pub fn max(self, other: Self) -> Self {
		// Removed takes precedence over Modified, which takes precedence over
		// Created
		match (self, other) {
			(Self::Removed, _) | (_, Self::Removed) => Self::Removed,

			(Self::Modified, _) | (_, Self::Modified) => Self::Modified,

			(Self::Created, Self::Created) => Self::Created,
		}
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
		Watch::Handle::FileChangeType::HandleFileChangeType,
	},
	Result,
	dev_log,
};
