//! # LibraryAir::Indexing::Store::StoreEntry::Save::BackupCorruptedIndex: rename `file_index.json` to `file_index.corrupted.{unix seconds}.json` when it exists

/// Rename `file_index.json` to `file_index.corrupted.{unix seconds}.json`
/// when it exists.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the rename fails.
pub async fn Fn(index_directory: &Path) -> Result<()> {
	let index_file = index_directory.join("file_index.json");

	let backup_file = index_directory.join(format!(
		"file_index.corrupted.{}.json",
		chrono::Utc::now().timestamp()
	));

	if !index_file.exists() {
		return Ok(());
	}

	// Rename corrupted file to backup
	tokio::fs::rename(&index_file, &backup_file).await.map_err(|e| {
		AirError::FileSystem(format!("Failed to backup corrupted index: {}", e))
	})?;

	dev_log!(
		"indexing",
		"[StoreEntry] Backed up corrupted index to: {}",
		backup_file.display()
	);

	Ok(())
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
