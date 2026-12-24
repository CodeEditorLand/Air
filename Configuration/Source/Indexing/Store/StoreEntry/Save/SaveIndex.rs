/// Serialise `index` to `file_index.json` via a temp file and rename.
///
/// # Errors
///
/// Returns `AirError::Serialization` when serialisation fails, or
/// `AirError::FileSystem` when the temp write or rename fails.
pub async fn Fn(index_directory:&Path, index:&FileIndex) -> Result<()> {
	let index_file = index_directory.join("file_index.json");

	let temp_file = index_directory.join("file_index.json.tmp");

	let content = A!(Serialization(
		serde_json::to_string_pretty(index),
		"Failed to serialize index"
	))?;

	// Write to temp file first
	A!(FileSystem(
		tokio::fs::write(&temp_file, content).await,
		"Failed to write temp index file"
	))?;

	// Atomic rename
	A!(FileSystem(
		tokio::fs::rename(&temp_file, &index_file).await,
		"Failed to rename index file"
	))?;

	dev_log!(
		"indexing",
		"[StoreEntry] Index saved to: {} ({} files, {} symbols)",
		index_file.display(),
		index.files.len(),
		index.symbol_index.len()
	);

	Ok(())
}

use std::path::{Path, PathBuf};
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
