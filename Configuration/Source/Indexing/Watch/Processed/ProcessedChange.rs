//! # LibraryAir::Indexing::Watch::Processed::ProcessedChange: one applied debounced change with its outcome

/// One applied debounced change with its outcome.
#[derive(Debug, Clone)]
pub struct ProcessedProcessedChange {
	/// Path the change belongs to.
	pub path: PathBuf,

	/// Change type that was applied.
	pub change_type: FileChangeType,

	/// Number of later events coalesced into the entry.
	pub suppressed_count: usize,

	/// Whether the index update succeeded.
	pub result: ProcessedChangeResult,
}

/// Validates one applied debounced change row body.
fn Validate_ProcessedChange(
	Body: &ProcessedProcessedChange,
) -> Result<(), String> {
	if Body.path.as_os_str().is_empty() {
		return Err(String::from(
			"AirIndexingProcessedChange needs a non-empty path",
		));
	}

	Ok(())
}

// Kind subject for one applied debounced change row.
Common::Define_Notice_Kind!(
	ProcessedChangeKind,
	"AirIndexingProcessedChange",
	ProcessedProcessedChange,
	Columns = ["path", "change_type", "suppressed_count", "result"],
	Validate = Validate_ProcessedChange
);

/// Canonical Container row for one applied debounced change.
pub type ProcessedChangeRow = Common::Notice::Container<ProcessedChangeKind>;

impl ProcessedProcessedChange {
	/// Stable NoticeID for one applied debounced change row: its path.
	pub fn Notice_ID(&self) -> String {
		format!("AirIndexingProcessedChange:{}", self.path.display())
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> ProcessedChangeRow {
		ProcessedChangeRow::From_Body(self.Notice_ID(), self)
	}
}

use std::path::PathBuf;

use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch::Handle::{
			FileChangeType::HandleFileChangeType as FileChangeType,
			ProcessedChangeResult::HandleProcessedChangeResult as ProcessedChangeResult,
		},
	},
	dev_log,
};
