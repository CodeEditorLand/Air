//! # LibraryAir::Indexing::Store::UpdateIndex::Update::UpdateFileContent: replace a text or JSON file's `content_index` entries with its tokens longer than two characters; return early for other MIME types

/// Replace a text or JSON file's `content_index` entries with its tokens
/// longer than two characters; return early for other MIME types.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the file cannot be read as a string.
pub async fn Fn(
	index: &mut FileIndex,

	file_path: &PathBuf,

	metadata: &FileMetadata,
) -> Result<()> {
	// Only index text files
	if !metadata.Body.mime_type.starts_with("text/")
		&& !metadata.Body.mime_type.contains("json")
	{
		return Ok(());
	}

	let content = tokio::fs::read_to_string(file_path).await.map_err(|e| {
		AirError::FileSystem(format!("Failed to read file content: {}", e))
	})?;

	// Remove file from existing content index entries
	for (_, files) in index.Body.content_index.iter_mut() {
		files.retain(|p| p != file_path);
	}

	// Token-based indexing
	let tokens =
		crate::Indexing::Process::ProcessContent::Detect::TokenizeContent::Fn(
			&content,
		);

	for token in tokens {
		if token.len() > 2 {
			// Only index tokens longer than 2 characters
			index
				.Body
				.content_index
				.entry(token)
				.or_insert_with(Vec::new)
				.push(file_path.clone());
		}
	}

	Ok(())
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
