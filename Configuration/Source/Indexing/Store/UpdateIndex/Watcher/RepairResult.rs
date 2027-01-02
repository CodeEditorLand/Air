//! # LibraryAir::Indexing::Store::UpdateIndex::Watcher::RepairResult: counters from a validation-and-repair pass

/// Counters from a validation-and-repair pass.
#[derive(Debug, Clone)]
pub struct WatcherRepairResult {
	/// One when consistency validation reported an error, else zero.
	pub repaired_files: u32,

	/// Empty index entries removed.
	pub removed_orphans: u32,

	/// Time taken in seconds.
	pub duration_seconds: f64,
}

/// Validates one validation-and-repair result row body.
fn Validate_RepairResult(Body: &WatcherRepairResult) -> Result<(), String> {
	if Body.repaired_files > 1 {
		return Err(String::from(
			"AirIndexingWatcherRepairResult repaired_files is zero or one",
		));
	}

	if !Body.duration_seconds.is_finite() || Body.duration_seconds < 0.0 {
		return Err(String::from(
			"AirIndexingWatcherRepairResult needs a non-negative finite duration_seconds",
		));
	}

	Ok(())
}

// Kind subject for one validation-and-repair result row.
Common::Define_Notice_Kind!(
	RepairResultKind,
	"AirIndexingWatcherRepairResult",
	WatcherRepairResult,
	Columns = ["repaired_files", "removed_orphans", "duration_seconds"],
	Validate = Validate_RepairResult
);

/// Canonical Container row for one validation-and-repair result.
pub type RepairResultRow = Common::Notice::Container<RepairResultKind>;

impl WatcherRepairResult {
	/// Stable NoticeID for one validation-and-repair result row.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingWatcherRepairResult:Repair")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> RepairResultRow {
		RepairResultRow::From_Body(self.Notice_ID(), self)
	}
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::{
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
	},
	dev_log,
};
