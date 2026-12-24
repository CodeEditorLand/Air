/// Log a consistency error, drop empty index entries and update metadata.
///
/// # Errors
///
/// Propagates `CleanupOrphanedEntries` and `UpdateIndexMetadata`, neither
/// of which fails.
pub async fn Fn(
	index:&mut FileIndex,
) -> Result<RepairResult> {
	let start_time = Instant::now();

	let mut repaired_files = 0u32;

	let removed_orphans;

	// Validate index consistency
	match crate::Indexing::State::UpdateState::Update::ValidateIndexConsistency::Fn(index) {
		Ok(()) => {},

		Err(e) => {
			dev_log!(
				"indexing",
				"warn: [UpdateIndex] Index validation failed: {}",
				e
			);

			repaired_files += 1;
		},
	}

	// Clean up orphaned entries
	removed_orphans =
		crate::Indexing::State::UpdateState::Update::CleanupOrphanedEntries::Fn(index)?;

	// Update index metadata
	crate::Indexing::State::UpdateState::Add::UpdateIndexMetadata::Fn(index)?;

	Ok(RepairResult {
		duration_seconds:start_time.elapsed().as_secs_f64(),
		removed_orphans,
		repaired_files,
	})
}

use std::{path::PathBuf, sync::Arc, time::Duration};
use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};
use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Store::UpdateIndex::Watcher::RepairResult::Struct as RepairResult;
