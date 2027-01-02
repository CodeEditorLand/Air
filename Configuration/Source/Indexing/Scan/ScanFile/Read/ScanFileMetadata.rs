//! # LibraryAir::Indexing::Scan::ScanFile::Read::ScanFileMetadata: read file metadata without reading content or extracting symbols

/// Read file metadata without reading content or extracting symbols.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata or modification time cannot
/// be read.
pub async fn Fn(file_path: &PathBuf) -> Result<FileMetadata> {
	let metadata = std::fs::metadata(file_path).map_err(|e| {
		AirError::FileSystem(format!("Failed to get file metadata: {}", e))
	})?;

	let modified_time = chrono::DateTime::<chrono::Utc>::from(
		metadata.modified().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to get modification time: {}",
				e
			))
		})?,
	);

	Ok(FileMetadataBody {
		checksum: String::new(),
		encoding: None,
		indexed_at: chrono::Utc::now(),
		is_symlink: metadata.file_type().is_symlink(),
		language: None,
		line_count: None,
		mime_type: "application/octet-stream".to_string(),
		modified: modified_time,
		path: file_path.clone(),
		permissions: GetPermissionsString(&metadata),
		size: metadata.len(),
		symbol_count: 0,
	}
	.Into_Row())
}

use std::path::PathBuf;

use crate::{
	AirError,
	Indexing::{
		Scan::ScanFile::Check::GetPermissionsString::Fn as GetPermissionsString,
		State::CreateState::Contract::FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
	},
	Result,
};
