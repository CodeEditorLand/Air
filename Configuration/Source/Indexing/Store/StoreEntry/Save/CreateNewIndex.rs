//! # LibraryAir::Indexing::Store::StoreEntry::Save::CreateNewIndex: delegate to `CreateState::Build::CreateNewIndex::Fn`

/// Delegate to `CreateState::Build::CreateNewIndex::Fn`.
pub fn Fn() -> FileIndex {
	use crate::Indexing::State::CreateState::Build::CreateNewIndex::Fn as StateCreateNewIndex;

	StateCreateNewIndex()
}

use std::path::{Path, PathBuf};

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
