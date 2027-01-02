//! # LibraryAir::Indexing::Store::StoreEntry::Load::ValidateIndexFormat: check that `file_index.json` parses as JSON

/// Check that `file_index.json` parses as JSON.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the file cannot be read, or
/// `AirError::Serialization` when it is not valid JSON.
pub async fn Fn(index_directory: &Path) -> Result<()> {
	let index_file = index_directory.join("file_index.json");

	let content =
		tokio::fs::read_to_string(&index_file).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read index file: {}", e))
		})?;

	// Try to parse as JSON
	let _: serde_json::Value = serde_json::from_str(&content).map_err(|e| {
		AirError::Serialization(format!("Index file is not valid JSON: {}", e))
	})?;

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
