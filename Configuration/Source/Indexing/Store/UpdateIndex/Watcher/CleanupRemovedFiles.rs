//! # LibraryAir::Indexing::Store::UpdateIndex::Watcher::CleanupRemovedFiles: remove every indexed path that no longer exists and update index metadata; existence-check errors are treated as still existing

/// Remove every indexed path that no longer exists and update index
/// metadata; existence-check errors are treated as still existing.
///
/// # Errors
///
/// Propagates `RemoveFileFromIndex` and `UpdateIndexMetadata`, neither of
/// which fails.
pub async fn Fn(index: &mut FileIndex) -> Result<u32> {
	let mut paths_to_remove = Vec::new();

	let all_paths: Vec<_> = index.Body.files.keys().cloned().collect();

	// One async existence check per indexed file, bounded by the blocking
	// pool, then the removals apply in the collected order.
	let Checked: Vec<(PathBuf, bool)> = futures::stream::iter(all_paths)
		.map(|path: PathBuf| {
			async move {
				let Exists = tokio::fs::try_exists(&path).await.unwrap_or(true);

				(path, Exists)
			}
		})
		.buffer_unordered(64)
		.collect()
		.await;

	for (path, Exists) in Checked {
		if !Exists {
			paths_to_remove.push(path);
		}
	}

	for path in &paths_to_remove {
		crate::Indexing::State::UpdateState::Add::RemoveFileFromIndex::Fn(
			index, path,
		)?;
	}

	// Update index metadata
	crate::Indexing::State::UpdateState::Add::UpdateIndexMetadata::Fn(index)?;

	dev_log!(
		"indexing",
		"[UpdateIndex] Cleaned up {} removed files",
		paths_to_remove.len()
	);

	Ok(paths_to_remove.len() as u32)
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::{
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
	},
	Result,
	dev_log,
};
