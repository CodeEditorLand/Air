//! # LibraryAir::Indexing::Scan::ScanDirectory::Scan::CheckDirectoryPermissions: verify the directory can be read by opening a `read_dir` handle on a blocking thread

/// Verify the directory can be read by opening a `read_dir` handle on a
/// blocking thread.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when `read_dir` fails, or the blocking
/// task's join error.
pub async fn Fn(path: &Path) -> Result<()> {
	Hosted::Execution::Spawn::Blocking(
		Hosted::Execution::Lane::ExecutionLane::Background,
		{
			let path = path.to_path_buf();

			move || {
				std::fs::read_dir(&path).map_err(|e| {
					AirError::FileSystem(format!(
						"Cannot read directory {}: {}",
						path.display(),
						e
					))
				})?;

				Ok(())
			}
		},
	)
	.await
	.await?
}

use std::{
	path::Path,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU32, Ordering},
	},
};

use futures::StreamExt;
use tokio::sync::Semaphore;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
