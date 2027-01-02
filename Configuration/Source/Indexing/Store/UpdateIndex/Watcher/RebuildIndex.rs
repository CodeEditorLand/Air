//! # LibraryAir::Indexing::Store::UpdateIndex::Watcher::RebuildIndex: clear the four index maps, scan the directories and re-index each file under `MaxParallelIndexing` permits, then update metadata

/// Clear the four index maps, scan the directories and re-index each file
/// under `MaxParallelIndexing` permits, then update metadata.
///
/// # Errors
///
/// Propagates scan and index-mutation errors, which the current helpers do
/// not produce; per-file indexing failures are logged only.
pub async fn Fn(
	index: &mut FileIndex,

	directories: Vec<String>,

	patterns: Vec<String>,

	config: &IndexingConfig,
) -> Result<UpdateBatchResult> {
	let Clock = Hosted::Time::System_Clock::New();

	let start_time = Clock.Uptime();

	// Clear current index
	index.Body.files.clear();

	index.Body.content_index.clear();

	index.Body.symbol_index.clear();

	index.Body.file_symbols.clear();

	// Scan directories
	let (files_to_index, scan_result) =
		crate::Indexing::Scan::ScanDirectory::Matches::ScanDirectoriesParallel::Fn(
			directories,

			patterns,

			config,

			config.MaxParallelIndexing.max(1) as usize,

			Vec::new(),

			0,
		)
		.await?;

	// Index all files
	let semaphore =
		Arc::new(Semaphore::new(config.MaxParallelIndexing.max(1) as usize));

	let mut tasks = Vec::new();

	for file_path in files_to_index {
		let Ok(permit) = semaphore.clone().acquire_owned().await else {
			continue;
		};

		let config_clone = config.clone();

		tasks.push(
			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					let _permit = permit;

					crate::Indexing::Scan::ScanFile::Read::IndexFileInternal::Fn(
				&file_path,

				&config_clone,

				&[],
			)
			.await
				},
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime"),
		);
	}

	let mut updated_count = 0u32;

	let mut total_size = 0u64;

	for task in tasks {
		match task.await {
			Ok(Ok((metadata, symbols))) => {
				let file_size = metadata.Body.size;

				crate::Indexing::State::UpdateState::Add::AddFileToIndex::Fn(
					index,
					metadata.Body.path.clone(),
					metadata,
					symbols,
				)?;

				updated_count += 1;

				total_size += file_size;
			},

			Ok(Err(e)) => {
				dev_log!(
					"indexing",
					"warn: [UpdateIndex] Rebuild task failed: {}",
					e
				);
			},

			Err(e) => {
				dev_log!(
					"indexing",
					"warn: [UpdateIndex] Rebuild task join failed: {}",
					e
				);
			},
		}
	}

	// Update index metadata
	crate::Indexing::State::UpdateState::Add::UpdateIndexMetadata::Fn(index)?;

	Ok(UpdateBatchResultBody {
		duration_seconds: Clock
			.Uptime()
			.saturating_sub(start_time)
			.as_secs_f64(),
		error_count: scan_result.Body.errors,
		removed_count: 0,
		total_size,
		updated_count,
	}
	.Into_Row())
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::{
			FileIndex::{
				ContractFileIndex as FileIndexBody,
				FileIndexRow as FileIndex,
			},
			FileMetadata::{
				ContractFileMetadata as FileMetadataBody,
				FileMetadataRow as FileMetadata,
			},
		},
		Store::UpdateIndex::Update::UpdateBatchResult::{
			UpdateBatchResultRow as UpdateBatchResult,
			UpdateUpdateBatchResult as UpdateBatchResultBody,
		},
	},
	Result,
	dev_log,
};
