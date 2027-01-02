//! # LibraryAir::Indexing::Watch::Handle::FileChangeInfo: pending change state for one path

/// Pending change state for one path.
#[derive(Debug, Clone)]
pub struct HandleFileChangeInfo {
	/// Path the change belongs to.
	pub path: PathBuf,

	/// Highest-precedence change type seen since the entry was created.
	pub change_type: FileChangeType,

	/// Monotonic uptime of the most recent change event.
	pub last_seen: std::time::Duration,

	/// Number of later events coalesced into this entry.
	pub suppressed_count: usize,
}

/// Validates one pending file change row body.
fn Validate_FileChangeInfo(Body: &HandleFileChangeInfo) -> Result<(), String> {
	if Body.path.as_os_str().is_empty() {
		return Err(String::from(
			"AirIndexingFileChangeInfo needs a non-empty path",
		));
	}

	Ok(())
}

// Kind subject for one pending file change row.
Common::Define_Notice_Kind!(
	FileChangeInfoKind,
	"AirIndexingFileChangeInfo",
	HandleFileChangeInfo,
	Columns = ["path", "change_type", "last_seen", "suppressed_count"],
	Validate = Validate_FileChangeInfo
);

/// Canonical Container row for one pending file change.
pub type FileChangeInfoRow = Common::Notice::Container<FileChangeInfoKind>;

impl HandleFileChangeInfo {
	/// Stable NoticeID for one pending file change row: its path.
	pub fn Notice_ID(&self) -> String {
		format!("AirIndexingFileChangeInfo:{}", self.path.display())
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> FileChangeInfoRow {
		FileChangeInfoRow::From_Body(self.Notice_ID(), self)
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
		Watch::Handle::FileChangeType::HandleFileChangeType as FileChangeType,
	},
	dev_log,
};
