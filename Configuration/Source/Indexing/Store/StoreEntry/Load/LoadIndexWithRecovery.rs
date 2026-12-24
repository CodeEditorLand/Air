use std::path::{Path, PathBuf};
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::StoreEntry::Save::LoadOrCreateIndex::Fn as LoadOrCreateIndex;

/// Retry `LoadOrCreateIndex` up to `max_retries` times, sleeping
/// `100 * (attempt + 1)` ms between attempts.
///
/// # Errors
///
/// Returns the last load error, or `AirError::Internal` when `max_retries`
/// is 0.
pub async fn Fn(
	index_directory:&Path,

	max_retries:usize,
) -> Result<FileIndex> {
	let mut last_error = None;

	for attempt in 0..max_retries {
		match LoadOrCreateIndex(index_directory).await {
			Ok(index) => {
				if attempt > 0 {
					dev_log!(
						"indexing",
						"[StoreEntry] Successfully loaded index after {} \
						 attempts",
						attempt + 1
					);
				}

				return Ok(index);
			},

			Err(e) => {
				last_error = Some(e);

				dev_log!(
					"indexing",
					"warn: [StoreEntry] Load attempt {} failed",
					attempt + 1
				);

				// Wait before retry
				if attempt < max_retries - 1 {
					tokio::time::sleep(tokio::time::Duration::from_millis(
						100 * (attempt + 1) as u64,
					))
					.await;
				}
			},
		}
	}

	Err(last_error.unwrap_or_else(|| {
		AirError::Internal("Failed to load index after retries".to_string())
	}))
}
