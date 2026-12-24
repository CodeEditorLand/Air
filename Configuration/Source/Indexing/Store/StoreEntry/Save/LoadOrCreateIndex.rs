use std::path::{Path, PathBuf};
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::StoreEntry::Save::BackupCorruptedIndex::Fn as BackupCorruptedIndex;
use crate::Indexing::Store::StoreEntry::Save::CreateNewIndex::Fn as CreateNewIndex;
use crate::Indexing::Store::StoreEntry::Save::LoadIndex::Fn as LoadIndex;

/// Load the index when present, or back up an unreadable one and return a
/// new empty index; return a new empty index when no file exists.
///
/// # Errors
///
/// Returns an error only when `BackupCorruptedIndex` fails.
pub async fn Fn(index_directory:&Path) -> Result<FileIndex> {
	let index_file = index_directory.join("file_index.json");

	if index_file.exists() {
		// Try to load existing index
		match LoadIndex(index_directory).await {
			Ok(index) => {
				dev_log!(
					"indexing",
					"[StoreEntry] Loaded index with {} files",
					index.files.len()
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
