/// Return the file size in bytes from metadata.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata cannot be read, or the
/// blocking task's join error.
pub async fn Fn(file_path:&PathBuf) -> Result<u64> {
	tokio::task::spawn_blocking({
		let file_path = file_path.to_path_buf();

		move || {
			let metadata = std::fs::metadata(&file_path).map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to get file metadata: {}",
					e
				))
			})?;

			Ok(metadata.len())
		}
	})
	.await?
}

use std::path::PathBuf;

use crate::AirError;
use crate::Result;
