//! # LibraryAir::Indexing::Store::StoreEntry::Load::LoadIndexWithRecovery: retry `LoadOrCreateIndex` up to `max_retries` times, sleeping `100 * (attempt + 1)` ms between attempts

/// Retry `LoadOrCreateIndex` up to `max_retries` times, sleeping
/// `100 * (attempt + 1)` ms between attempts.
///
/// # Errors
///
/// Returns the last load error, or `AirError::Internal` when `max_retries`
/// is 0.
pub async fn Fn(
	index_directory: &Path,

	max_retries: usize,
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

use std::path::{Path, PathBuf};

use crate::{
	AirError,
	Indexing::{
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Store::StoreEntry::Save::LoadOrCreateIndex::Fn as LoadOrCreateIndex,
	},
	Result,
	dev_log,
};
