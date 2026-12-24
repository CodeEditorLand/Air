/// Remove a missing file, skip an unchanged one, or re-scan and replace a
/// changed one.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata, modification time or file
/// reading fails, and propagates `IndexFileInternal` errors.
pub async fn Fn(
	index:&mut FileIndex,

	file_path:&PathBuf,

	config:&IndexingConfig,
) -> Result<Option<FileMetadata>> {
	let start_time = Instant::now();

	// Check if file still exists
	if !file_path.exists() {
		// File was deleted, remove from index
		crate::Indexing::State::UpdateState::Add::RemoveFileFromIndex::Fn(
			index, file_path,
		)?;

		dev_log!(
			"indexing",
			"[UpdateIndex] Removed deleted file: {}",
			file_path.display()
		);

		return Ok(None);
	}

	// Get current file metadata
	let current_metadata = std::fs::metadata(file_path).map_err(|e| {
		AirError::FileSystem(format!("Failed to get file metadata: {}", e))
	})?;

	let _current_modified_time = chrono::DateTime::<chrono::Utc>::from(
		current_metadata.modified().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to get modification time: {}",
				e
			))
		})?,
	);

	// Check if we need to update this file
	let needs_update = match index.files.get(file_path) {
		Some(old_metadata) => {
			// Update if checksums don't match (content changed)
			let checksum = crate::Indexing::Scan::ScanFile::Check::CalculateChecksum::Fn(
				&A!(tokio::fs::read(file_path).await |> Default),
			);

			old_metadata.checksum != checksum
		},

		None => {
			// File not in index, needs to be added
			true
		},
	};

	if !needs_update {
		dev_log!("indexing", "file unchanged: {}", file_path.display());

		return Ok(index.files.get(file_path).cloned());
	}

	let (metadata, symbols) = IndexFileInternal(file_path, config, &[]).await?;

	// Update the index
	crate::Indexing::State::UpdateState::Add::RemoveFileFromIndex::Fn(index, file_path)?;

	crate::Indexing::State::UpdateState::Add::AddFileToIndex::Fn(
		index,
		file_path.clone(),
		metadata.clone(),
		symbols,
	)?;

	// Update index metadata
	UpdateIndexMetadata(index)?;

	dev_log!(
		"indexing",
		"updated {} in {}ms ({} symbols)",
		file_path.display(),
		start_time.elapsed().as_millis(),
		metadata.symbol_count
	);

	// Scan the file
	use crate::Indexing::Scan::ScanFile::Read::IndexFileInternal::Fn as IndexFileInternal;
use crate::Indexing::State::UpdateState::Add::UpdateIndexMetadata::Fn as UpdateIndexMetadata;

	Ok(Some(metadata))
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
