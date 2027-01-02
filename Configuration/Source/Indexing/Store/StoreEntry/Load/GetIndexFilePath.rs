//! # LibraryAir::Indexing::Store::StoreEntry::Load::GetIndexFilePath: return `index_directory/file_index.json`

/// Return `index_directory/file_index.json`.
pub fn Fn(index_directory: &Path) -> PathBuf {
	index_directory.join("file_index.json")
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
