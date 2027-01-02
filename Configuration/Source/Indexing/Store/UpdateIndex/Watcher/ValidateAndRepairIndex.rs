//! # LibraryAir::Indexing::Store::UpdateIndex::Watcher::ValidateAndRepairIndex: log a consistency error, drop empty index entries and update metadata

/// Log a consistency error, drop empty index entries and update metadata.
///
/// # Errors
///
/// Propagates `CleanupOrphanedEntries` and `UpdateIndexMetadata`, neither
/// of which fails.
pub async fn Fn(index: &mut FileIndex) -> Result<RepairResult> {
	let Clock = Hosted::Time::System_Clock::New();

	let start_time = Clock.Uptime();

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

	Ok(RepairResultBody {
		duration_seconds: Clock
			.Uptime()
			.saturating_sub(start_time)
			.as_secs_f64(),
		removed_orphans,
		repaired_files,
	}
	.Into_Row())
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::{
			FileIndex::{
				ContractFileIndex as FileIndexBody,
				FileIndexRow as FileIndex,
			},
			FileMetadata::{
				ContractFileMetadata as FileMetadataBody,
				FileMetadataRow as FileMetadata,
			},
		},
		Store::UpdateIndex::Watcher::RepairResult::{
			RepairResultRow as RepairResult,
			WatcherRepairResult as RepairResultBody,
		},
	},
	Result,
	dev_log,
};
