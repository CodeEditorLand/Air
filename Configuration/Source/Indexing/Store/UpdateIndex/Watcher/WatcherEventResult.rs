//! # LibraryAir::Indexing::Store::UpdateIndex::Watcher::WatcherEventResult: counters from one watcher event

/// Counters from one watcher event.
#[derive(Debug, Clone)]
pub struct WatcherWatcherEventResult {
	/// Paths whose update call returned `Ok`.
	pub updated: u32,

	/// Paths removed from the index.
	pub removed: u32,
}

/// Validates one watcher event result row body.
fn Validate_WatcherEventResult(
	_Body: &WatcherWatcherEventResult,
) -> Result<(), String> {
	Ok(())
}

// Kind subject for one watcher event result row.
Common::Define_Notice_Kind!(
	WatcherEventResultKind,
	"AirIndexingWatcherEventResult",
	WatcherWatcherEventResult,
	Columns = ["updated", "removed"],
	Validate = Validate_WatcherEventResult
);

/// Canonical Container row for one watcher event result.
pub type WatcherEventResultRow =
	Common::Notice::Container<WatcherEventResultKind>;

impl WatcherWatcherEventResult {
	/// Stable NoticeID for one watcher event result row.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingWatcherEventResult:Event")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> WatcherEventResultRow {
		WatcherEventResultRow::From_Body(self.Notice_ID(), self)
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
