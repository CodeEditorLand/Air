/// Return whether `file_index.json` exists and its metadata can be read.
///
/// # Errors
///
/// Never returns `Err`; missing files and metadata errors yield `Ok(false)`.
pub async fn Fn(index_directory:&Path) -> Result<bool> {
	let index_file = index_directory.join("file_index.json");

	if !index_file.exists() {
		return Ok(false);
	}

	// Try to read metadata to verify accessibility
	match tokio::fs::metadata(&index_file).await {
		Ok(_) => Ok(true),

		Err(_) => Ok(false),
	}
}

use std::path::{Path, PathBuf};
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
