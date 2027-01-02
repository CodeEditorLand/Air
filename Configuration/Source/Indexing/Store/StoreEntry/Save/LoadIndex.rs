//! # LibraryAir::Indexing::Store::StoreEntry::Save::LoadIndex: load and verify `file_index.json`, requiring a non-empty version and checksum and a matching recomputed checksum

/// Load and verify `file_index.json`, requiring a non-empty version and
/// checksum and a matching recomputed checksum.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the file is missing or unreadable,
/// `AirError::Serialization` when parsing or checksum verification fails, or
/// `AirError::Validation` when a loaded row fails validation.
pub async fn Fn(index_directory: &Path) -> Result<FileIndex> {
	let index_file = index_directory.join("file_index.json");

	A!(Guard(
		index_file.exists(),
		AirError::FileSystem(format!(
			"Index file does not exist: {}",
			index_file.display()
		))
	));

	let content =
		tokio::fs::read_to_string(&index_file).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read index file: {}", e))
		})?;

	let Body: FileIndexBody = serde_json::from_str(&content).map_err(|e| {
		AirError::Serialization(format!("Failed to parse index file: {}", e))
	})?;

	let index: FileIndex = Body.Into_Row();

	// Verify index structure
	if index.Body.index_version.is_empty()
		|| index.Body.index_checksum.is_empty()
	{
		return Err(AirError::Serialization(
			"Index missing version or checksum".to_string(),
		));
	}

	let expected_checksum = CalculateIndexChecksum(&index)?;

	if index.Body.index_checksum != expected_checksum {
		return Err(AirError::Serialization(format!(
			"Index checksum mismatch: expected {}, got {}",
			expected_checksum, index.Body.index_checksum
		)));
	}

	index.Validate().map_err(AirError::Validation)?;

	// Verify index checksum
	use crate::Indexing::State::CreateState::Build::CalculateIndexChecksum::Fn as CalculateIndexChecksum;

	Ok(index)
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
