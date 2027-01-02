//! # LibraryAir::Indexing::Watch::Processed::EventKindToChangeType: map a notify event kind to `Created`, `Modified` or `Removed`; other kinds map to `None`

/// Map a notify event kind to `Created`, `Modified` or `Removed`; other
/// kinds map to `None`.
pub fn Fn(kind: notify::EventKind) -> Option<FileChangeType> {
	match kind {
		notify::EventKind::Create(_) => Some(FileChangeType::Created),

		notify::EventKind::Modify(_) => Some(FileChangeType::Modified),

		notify::EventKind::Remove(_) => Some(FileChangeType::Removed),

		_ => None,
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
		Watch::Handle::FileChangeType::HandleFileChangeType as FileChangeType,
	},
	Result,
	dev_log,
};
