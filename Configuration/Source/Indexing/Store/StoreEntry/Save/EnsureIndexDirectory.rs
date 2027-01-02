//! # LibraryAir::Indexing::Store::StoreEntry::Save::EnsureIndexDirectory: create the index directory and any missing parents

/// Create the index directory and any missing parents.
///
/// # Errors
///
/// Returns `AirError::Configuration` when `create_dir_all` fails.
pub async fn Fn(index_directory: &Path) -> Result<()> {
	tokio::fs::create_dir_all(index_directory).await.map_err(|e| {
		AirError::Configuration(format!(
			"Failed to create index directory {}: {}",
			index_directory.display(),
			e
		))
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
