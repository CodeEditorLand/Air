//! # LibraryAir::Indexing::Scan::ScanDirectory::Matches::ScanDirectoriesParallel: run `ScanDirectory` for each directory under a semaphore, merging the files and counters and logging per-directory failures as errors

/// Run `ScanDirectory` for each directory under a semaphore, merging the
/// files and counters and logging per-directory failures as errors.
///
/// `exclude_patterns` and `max_depth` are forwarded unchanged to every
/// `ScanDirectory` call (`max_depth` 0 keeps the default bound of 10).
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the service call surface.
pub async fn Fn(
	directories: Vec<String>,

	patterns: Vec<String>,

	config: &IndexingConfig,

	max_parallel: usize,

	exclude_patterns: Vec<String>,

	max_depth: u32,
) -> Result<(Vec<std::path::PathBuf>, ScanDirectoryResult)> {
	let semaphore = Arc::new(Semaphore::new(max_parallel));

	let mut all_files = Vec::new();

	let mut total_result = ScanDirectoryResultBody {
		errors: 0,

		files_found: 0,

		files_skipped: 0,

		total_size: 0,
	};

	let mut scan_tasks = Vec::new();

	for directory in directories {
		let Ok(permit) = semaphore.clone().acquire_owned().await else {
			continue;
		};

		let config_clone = config.clone();

		let patterns_clone = patterns.clone();

		let exclude_patterns_clone = exclude_patterns.clone();

		scan_tasks.push(
			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let _permit = permit;

					ScanDirectory(
						&directory,
						patterns_clone,
						&config_clone,
						max_parallel,
						exclude_patterns_clone,
						max_depth,
					)
					.await
				},
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime"),
		);
	}

	// Collect results
	for task in scan_tasks {
		match task.await {
			Ok(Ok((files, result))) => {
				all_files.extend(files);

				total_result.files_found += result.Body.files_found;

				total_result.files_skipped += result.Body.files_skipped;

				total_result.errors += result.Body.errors;

				total_result.total_size += result.Body.total_size;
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

	Ok((all_files, total_result.Into_Row()))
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
		Scan::ScanDirectory::Scan::{
			ScanDirectory::Fn as ScanDirectory,
			ScanDirectoryResult::{
				ScanDirectoryResultRow as ScanDirectoryResult,
				ScanScanDirectoryResult as ScanDirectoryResultBody,
			},
		},
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
	},
	Result,
	dev_log,
};
