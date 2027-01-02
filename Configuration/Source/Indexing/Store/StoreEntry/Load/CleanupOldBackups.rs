//! # LibraryAir::Indexing::Store::StoreEntry::Load::CleanupOldBackups: remove all but the `keep_count` newest `file_index.corrupted.*.json` backups, returning the number removed

/// Remove all but the `keep_count` newest `file_index.corrupted.*.json`
/// backups, returning the number removed.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the directory or an entry cannot be
/// read; individual removal failures are logged, not returned.
pub async fn Fn(index_directory: &Path, keep_count: usize) -> Result<usize> {
	let mut entries =
		tokio::fs::read_dir(index_directory).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read index directory: {}",
				e
			))
		})?;

	let mut backups = Vec::new();

	while let Some(entry) = entries.next_entry().await.map_err(|e| {
		AirError::FileSystem(format!("Failed to read directory entry: {}", e))
	})? {
		let file_name = A!(entry.file_name() |> Lossy);

		if file_name.starts_with("file_index.corrupted.")
			&& file_name.ends_with(".json")
		{
			match entry.metadata().await {
				Ok(metadata) => {
					match metadata.modified() {
						Ok(modified) => {
							backups.push((entry.path(), modified));
						},

						Err(_) => {},
					}
				},

				Err(_) => {},
			}
		}
	}

	// Sort by modified time (oldest first)
	backups.sort_by_key(|b| b.1);

	let mut removed_count = 0;

	// Remove old backups beyond keep_count
	for (path, _) in
		backups.iter().take(backups.len().saturating_sub(keep_count))
	{
		match tokio::fs::remove_file(path).await {
			Ok(_) => {
				dev_log!(
					"indexing",
					"[StoreEntry] Removed old backup: {}",
					path.display()
				);

				removed_count += 1;
			},

			Err(e) => {
				dev_log!(
					"indexing",
					"warn: [StoreEntry] Failed to remove backup {}: {}",
					path.display(),
					e
				);
			},
		}
	}

	Ok(removed_count)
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
