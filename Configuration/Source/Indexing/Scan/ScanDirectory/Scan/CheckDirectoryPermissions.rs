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
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;

/// Verify the directory can be read by opening a `read_dir` handle on a
/// blocking thread.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when `read_dir` fails, or the blocking
/// task's join error.
pub async fn Fn(path:&Path) -> Result<()> {
	tokio::task::spawn_blocking({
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
	})
	.await?
}
