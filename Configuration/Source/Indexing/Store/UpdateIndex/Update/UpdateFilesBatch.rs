//! # LibraryAir::Indexing::Store::UpdateIndex::Update::UpdateFilesBatch: apply `UpdateSingleFile` to each path, counting updates, removals and logged failures, then update index metadata

/// Apply `UpdateSingleFile` to each path, counting updates, removals and
/// logged failures, then update index metadata.
///
/// # Errors
///
/// Propagates `UpdateIndexMetadata`, which never fails; per-file errors are
/// counted in `error_count`.
pub async fn Fn(
	index: &mut FileIndex,

	file_paths: Vec<PathBuf>,

	config: &IndexingConfig,
) -> Result<UpdateBatchResult> {
	let Clock = Hosted::Time::System_Clock::New();

	let start_time = Clock.Uptime();

	let mut updated_count = 0u32;

	let mut removed_count = 0u32;

	let mut error_count = 0u32;

	let mut total_size = 0u64;

	for file_path in file_paths {
		match UpdateSingleFile(index, &file_path, config).await {
			Ok(Some(metadata)) => {
				updated_count += 1;

				total_size += metadata.Body.size;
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

	Ok(UpdateBatchResultBody {
		duration_seconds: Clock
			.Uptime()
			.saturating_sub(start_time)
			.as_secs_f64(),
		error_count,
		removed_count,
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
		Store::UpdateIndex::Update::{
			UpdateBatchResult::{
				UpdateBatchResultRow as UpdateBatchResult,
				UpdateUpdateBatchResult as UpdateBatchResultBody,
			},
			UpdateSingleFile::Fn as UpdateSingleFile,
		},
	},
	Result,
	dev_log,
};
