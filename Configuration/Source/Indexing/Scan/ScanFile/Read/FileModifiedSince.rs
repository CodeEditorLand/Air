//! # LibraryAir::Indexing::Scan::ScanFile::Read::FileModifiedSince: return whether the file's modification time is later than `last_indexed`

/// Return whether the file's modification time is later than `last_indexed`.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata or modification time cannot
/// be read.
pub fn Fn(
	file_path: &PathBuf,

	last_indexed: chrono::DateTime<chrono::Utc>,
) -> Result<bool> {
	let metadata = std::fs::metadata(file_path).map_err(|e| {
		AirError::FileSystem(format!("Failed to get file metadata: {}", e))
	})?;

	Ok(chrono::DateTime::<chrono::Utc>::from(metadata.modified().map_err(
		|e| {
			AirError::FileSystem(format!(
				"Failed to get modification time: {}",
				e
			))
		},
	)?) > last_indexed)
}

use std::path::PathBuf;

use crate::{AirError, Result};
