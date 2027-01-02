//! # LibraryAir::Indexing::Store::UpdateIndex::Update::UpdateSingleFile: remove a missing file, skip an unchanged one, or re-scan and replace a changed one

/// Remove a missing file, skip an unchanged one, or re-scan and replace a
/// changed one.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata, modification time or file
/// reading fails, and propagates `IndexFileInternal` errors.
pub async fn Fn(
	index: &mut FileIndex,

	file_path: &PathBuf,

	config: &IndexingConfig,
) -> Result<Option<FileMetadata>> {
	let Clock = Hosted::Time::System_Clock::New();

	let start_time = Clock.Uptime();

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
	let needs_update = match index.Body.files.get(file_path) {
		Some(old_metadata) => {
			// Update if checksums don't match (content changed)
			let checksum =
				crate::Indexing::Scan::ScanFile::Check::CalculateChecksum::Fn(
					&A!(tokio::fs::read(file_path).await |> Default),
				);

			old_metadata.Body.checksum != checksum
		},

		None => {
			// File not in index, needs to be added
			true
		},
	};

	if !needs_update {
		dev_log!("indexing", "file unchanged: {}", file_path.display());

		return Ok(index.Body.files.get(file_path).cloned());
	}

	let (metadata, symbols) = IndexFileInternal(file_path, config, &[]).await?;

	// Update the index
	crate::Indexing::State::UpdateState::Add::RemoveFileFromIndex::Fn(
		index, file_path,
	)?;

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
		Clock.Uptime().saturating_sub(start_time).as_millis(),
		metadata.Body.symbol_count
	);

	// Scan the file
	use crate::Indexing::{
		Scan::ScanFile::Read::IndexFileInternal::Fn as IndexFileInternal,
		State::UpdateState::Add::UpdateIndexMetadata::Fn as UpdateIndexMetadata,
	};

	Ok(Some(metadata))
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
