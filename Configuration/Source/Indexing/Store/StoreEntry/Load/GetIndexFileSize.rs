//! # LibraryAir::Indexing::Store::StoreEntry::Load::GetIndexFileSize: return the size of `file_index.json` in bytes

/// Return the size of `file_index.json` in bytes.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata cannot be read.
pub async fn Fn(index_directory: &Path) -> Result<u64> {
	let index_file = index_directory.join("file_index.json");

	let metadata = tokio::fs::metadata(&index_file).await.map_err(|e| {
		AirError::FileSystem(format!(
			"Failed to get index file metadata: {}",
			e
		))
	})?;

	Ok(metadata.len())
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
