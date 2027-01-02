//! # LibraryAir::Indexing::Store::StoreEntry::Save::LoadOrCreateIndex: load the index when present, or back up an unreadable one and return a new empty index; return a new empty index when no file exists

/// Load the index when present, or back up an unreadable one and return a
/// new empty index; return a new empty index when no file exists.
///
/// # Errors
///
/// Returns an error only when `BackupCorruptedIndex` fails.
pub async fn Fn(index_directory: &Path) -> Result<FileIndex> {
	let index_file = index_directory.join("file_index.json");

	if index_file.exists() {
		// Try to load existing index
		match LoadIndex(index_directory).await {
			Ok(index) => {
				dev_log!(
					"indexing",
					"[StoreEntry] Loaded index with {} files",
					index.Body.files.len()
				);

				Ok(index)
			},

			Err(e) => {
				dev_log!(
					"indexing",
					"warn: [StoreEntry] Failed to load index (may be \
					 corrupted): {}. Creating new index.",
					e
				);

				// Backup corrupted index
				BackupCorruptedIndex(index_directory).await?;

				Ok(CreateNewIndex())
			},
		}
	} else {
		// Create new index
		Ok(CreateNewIndex())
	}
}

use std::path::{Path, PathBuf};

use crate::{
	AirError,
	Indexing::{
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Store::StoreEntry::Save::{
			BackupCorruptedIndex::Fn as BackupCorruptedIndex,
			CreateNewIndex::Fn as CreateNewIndex,
			LoadIndex::Fn as LoadIndex,
		},
	},
	Result,
	dev_log,
};
