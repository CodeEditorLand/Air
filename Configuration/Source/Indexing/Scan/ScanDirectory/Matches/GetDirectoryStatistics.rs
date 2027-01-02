//! # LibraryAir::Indexing::Scan::ScanDirectory::Matches::GetDirectoryStatistics: walk a directory and count files, directories, hidden entries and total bytes without reading file contents

/// Walk a directory and count files, directories, hidden entries and total
/// bytes without reading file contents.
///
/// # Errors
///
/// Returns an error when path expansion fails or the path is not an existing
/// directory.
pub async fn Fn(
	path: &str,

	max_depth: Option<usize>,
) -> Result<DirectoryStatistics> {
	let directory_path =
		crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(path)?;

	A!(Guard(
		directory_path.exists() && directory_path.is_dir(),
		AirError::FileSystem(format!("Invalid directory: {}", path))
	));

	// The walker fans entries out across its own worker threads; each count is
	// one relaxed atomic increment and the totals are read after the walk.
	let FileCount = Arc::new(std::sync::atomic::AtomicU64::new(0));

	let TotalSize = Arc::new(std::sync::atomic::AtomicU64::new(0));

	let DirectoryCount = Arc::new(std::sync::atomic::AtomicU64::new(0));

	let HiddenCount = Arc::new(std::sync::atomic::AtomicU64::new(0));

	let mut Builder = ignore::WalkBuilder::new(&directory_path);

	Builder.max_depth(max_depth).hidden(true).follow_links(false);

	Builder.build_parallel().run(|| {
		let FileCount = Arc::clone(&FileCount);

		let TotalSize = Arc::clone(&TotalSize);

		let DirectoryCount = Arc::clone(&DirectoryCount);

		let HiddenCount = Arc::clone(&HiddenCount);

		Box::new(move |Result| {
			let entry = Compositional::Recover! {
				Result: Result,
				Miss: return ignore::WalkState::Continue,
			};

			let file_type = A!(Let_Some(entry.file_type(), file_type, {
				return ignore::WalkState::Continue;
			}));

			if file_type.is_file() {
				FileCount.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

				match entry.metadata() {
					Ok(metadata) => {
						TotalSize.fetch_add(
							metadata.len(),
							std::sync::atomic::Ordering::Relaxed,
						);
					},

					Err(_) => {},
				}
			} else if file_type.is_dir() {
				DirectoryCount
					.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
			}

			if entry.depth() > 0
				&& entry
					.path()
					.components()
					.any(|c| c.as_os_str().to_string_lossy().starts_with('.'))
			{
				HiddenCount.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
			}

			ignore::WalkState::Continue
		})
	});

	let file_count = FileCount.load(std::sync::atomic::Ordering::Relaxed);

	let total_size = TotalSize.load(std::sync::atomic::Ordering::Relaxed);

	Ok(DirectoryStatisticsBody {
		directory_count: DirectoryCount
			.load(std::sync::atomic::Ordering::Relaxed),
		file_count,
		hidden_count: HiddenCount.load(std::sync::atomic::Ordering::Relaxed),
		total_size,
	}
	.Into_Row())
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
	Indexing::{
		Scan::ScanDirectory::Matches::DirectoryStatistics::{
			DirectoryStatisticsRow as DirectoryStatistics,
			MatchesDirectoryStatistics as DirectoryStatisticsBody,
		},
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
	},
	Result,
	dev_log,
};
