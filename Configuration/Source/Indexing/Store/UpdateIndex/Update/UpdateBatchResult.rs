//! # LibraryAir::Indexing::Store::UpdateIndex::Update::UpdateBatchResult: counters from a batch update or rebuild

/// Counters from a batch update or rebuild.
#[derive(Debug, Clone)]
pub struct UpdateUpdateBatchResult {
	/// Files updated or added.
	pub updated_count: u32,

	/// Files removed from the index.
	pub removed_count: u32,

	/// Files whose update failed.
	pub error_count: u32,

	/// Total size in bytes of updated files.
	pub total_size: u64,

	/// Time taken in seconds.
	pub duration_seconds: f64,
}

/// Validates one batch update result row body.
fn Validate_UpdateBatchResult(
	Body: &UpdateUpdateBatchResult,
) -> Result<(), String> {
	if !Body.duration_seconds.is_finite() || Body.duration_seconds < 0.0 {
		return Err(String::from(
			"AirIndexingUpdateBatchResult needs a non-negative finite duration_seconds",
		));
	}

	Ok(())
}

// Kind subject for one batch update result row.
Common::Define_Notice_Kind!(
	UpdateBatchResultKind,
	"AirIndexingUpdateBatchResult",
	UpdateUpdateBatchResult,
	Columns = [
		"updated_count",
		"removed_count",
		"error_count",
		"total_size",
		"duration_seconds"
	],
	Validate = Validate_UpdateBatchResult
);

/// Canonical Container row for one batch update result.
pub type UpdateBatchResultRow =
	Common::Notice::Container<UpdateBatchResultKind>;

impl UpdateUpdateBatchResult {
	/// Stable NoticeID for one batch update result row.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingUpdateBatchResult:Batch")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> UpdateBatchResultRow {
		UpdateBatchResultRow::From_Body(self.Notice_ID(), self)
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
