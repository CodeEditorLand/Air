//! # LibraryAir::Indexing::Scan::ScanFile::Read::ValidateFileAccess: return whether the file's metadata can be read and the file opened for reading

/// Return whether the file's metadata can be read and the file opened for
/// reading.
pub async fn Fn(file_path: &PathBuf) -> bool {
	Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		{
			let file_path = file_path.to_path_buf();

			move || {
				// Try to read file metadata
				let can_access = std::fs::metadata(&file_path).is_ok();

				if can_access {
					// Try to open file for reading
					std::fs::File::open(&file_path).is_ok()
				} else {
					false
				}
			}
		},
	)
	.await
	.await
	.unwrap_or(false)
}

use std::path::PathBuf;
