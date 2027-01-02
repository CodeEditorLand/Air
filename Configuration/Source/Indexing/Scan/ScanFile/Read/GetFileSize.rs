//! # LibraryAir::Indexing::Scan::ScanFile::Read::GetFileSize: return the file size in bytes from metadata through the shared local file-operation port

/// Return the file size in bytes from metadata through the shared local
/// file-operation port.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata cannot be read, or the
/// blocking task's join error.
pub async fn Fn(file_path: &PathBuf) -> Result<u64> {
	Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		{
			let file_path = file_path.to_path_buf();

			move || {
				let Port = Hosted::File::Port::Local::PortLocal::New();

				let Metadata = Port.Stat(&file_path).map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to get file metadata: {}",
						e
					))
				})?;

				Ok(Metadata.Size)
			}
		},
	)
	.await
	.await?
}

use std::path::PathBuf;

use Hosted::File::Port::{Local, Provider, Provider::PortProvider as _};

use crate::{AirError, Result};
