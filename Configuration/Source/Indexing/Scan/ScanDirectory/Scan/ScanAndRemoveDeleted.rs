//! # LibraryAir::Indexing::Scan::ScanDirectory::Scan::ScanAndRemoveDeleted: remove indexed files under `directory_path` that no longer exist from all four index maps and return the number removed; an existence-check error is treated as still existing

/// Remove indexed files under `directory_path` that no longer exist from all
/// four index maps and return the number removed; an existence-check error is
/// treated as still existing.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the service call surface.
pub async fn Fn(index: &mut FileIndex, directory_path: &Path) -> Result<u32> {
	let mut paths_to_remove = Vec::new();

	let all_paths: Vec<_> = index.Body.files.keys().cloned().collect();

	// One async existence check per indexed file, bounded by the blocking
	// pool, then the removals apply in the collected order.
	let Checked: Vec<(std::path::PathBuf, bool)> =
		futures::stream::iter(all_paths)
			.map(|path: std::path::PathBuf| {
				async move {
					let Exists =
						tokio::fs::try_exists(&path).await.unwrap_or(true);

					(path, Exists)
				}
			})
			.buffer_unordered(64)
			.collect()
			.await;

	for (path, Exists) in Checked {
		if !Exists && path.starts_with(directory_path) {
			paths_to_remove.push(path);
		}
	}

	let removed_count = paths_to_remove.len();

	for path in paths_to_remove {
		index.Body.files.remove(&path);

		index.Body.file_symbols.remove(&path);

		// Remove from symbol index
		for (_, locations) in index.Body.symbol_index.iter_mut() {
			locations.retain(|loc| loc.Body.file_path != path);
		}

		// Remove from content index
		for (_, files) in index.Body.content_index.iter_mut() {
			files.retain(|p| p != &path);
		}
	}

	Ok(removed_count as u32)
}

use std::{
	path::Path,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU32, Ordering},
	},
};

use futures::StreamExt;
use tokio::sync::Semaphore;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
