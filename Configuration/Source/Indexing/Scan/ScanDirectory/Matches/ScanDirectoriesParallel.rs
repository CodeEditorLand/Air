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
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Scan::ScanDirectory::Scan::ScanDirectory::Fn as ScanDirectory;
use crate::Indexing::Scan::ScanDirectory::Scan::ScanDirectoryResult::Struct as ScanDirectoryResult;

/// Run `ScanDirectory` for each directory under a semaphore, merging the
/// files and counters and logging per-directory failures as errors.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the service call surface.
pub async fn Fn(
	directories:Vec<String>,

	patterns:Vec<String>,

	config:&IndexingConfig,

	max_parallel:usize,
) -> Result<(Vec<std::path::PathBuf>, ScanDirectoryResult)> {
	let semaphore = Arc::new(Semaphore::new(max_parallel));

	let mut all_files = Vec::new();

	let mut total_result = ScanDirectoryResult {
		errors:0,

		files_found:0,

		files_skipped:0,

		total_size:0,
	};

	let mut scan_tasks = Vec::new();

	for directory in directories {
		let Ok(permit) = semaphore.clone().acquire_owned().await else {
			continue;
		};

		let config_clone = config.clone();

		let patterns_clone = patterns.clone();

		scan_tasks.push(tokio::spawn(async move {
			let _permit = permit;

			ScanDirectory(
				&directory,
				patterns_clone,
				&config_clone,
				max_parallel,
			)
			.await
		}));
	}

	// Collect results
	for task in scan_tasks {
		match task.await {
			Ok(Ok((files, result))) => {
				all_files.extend(files);

				total_result.files_found += result.files_found;

				total_result.files_skipped += result.files_skipped;

				total_result.errors += result.errors;

				total_result.total_size += result.total_size;
			},

			Ok(Err(e)) => {
				dev_log!(
					"indexing",
					"error: [ScanDirectory] Parallel scan failed: {}",
					e
				);

				total_result.errors += 1;
			},

			Err(e) => {
				dev_log!(
					"indexing",
					"error: [ScanDirectory] Parallel task panicked: {}",
					e
				);

				total_result.errors += 1;
			},
		}
	}

	Ok((all_files, total_result))
}
