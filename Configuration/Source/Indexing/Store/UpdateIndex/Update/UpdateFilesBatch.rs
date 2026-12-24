/// Apply `UpdateSingleFile` to each path, counting updates, removals and
/// logged failures, then update index metadata.
///
/// # Errors
///
/// Propagates `UpdateIndexMetadata`, which never fails; per-file errors are
/// counted in `error_count`.
pub async fn Fn(
	index:&mut FileIndex,

	file_paths:Vec<PathBuf>,

	config:&IndexingConfig,
) -> Result<UpdateBatchResult> {
	let start_time = Instant::now();

	let mut updated_count = 0u32;

	let mut removed_count = 0u32;

	let mut error_count = 0u32;

	let mut total_size = 0u64;

	for file_path in file_paths {
		match UpdateSingleFile(index, &file_path, config).await {
			Ok(Some(metadata)) => {
				updated_count += 1;

				total_size += metadata.size;
			},

			Ok(None) => {
				removed_count += 1;
			},

			Err(e) => {
				dev_log!(
					"indexing",
					"warn: [UpdateIndex] Failed to update file {}: {}",
					file_path.display(),
					e
				);

				error_count += 1;
			},
		}
	}

	// Update index metadata
	crate::Indexing::State::UpdateState::Add::UpdateIndexMetadata::Fn(index)?;

	Ok(UpdateBatchResult {
		duration_seconds:start_time.elapsed().as_secs_f64(),
		error_count,
		removed_count,
		total_size,
		updated_count,
	})
}

use std::{path::PathBuf, sync::Arc, time::Duration};
use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::UpdateIndex::Update::UpdateBatchResult::Struct as UpdateBatchResult;
use crate::Indexing::Store::UpdateIndex::Update::UpdateSingleFile::Fn as UpdateSingleFile;
