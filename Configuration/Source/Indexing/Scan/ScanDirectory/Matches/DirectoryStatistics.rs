//! # LibraryAir::Indexing::Scan::ScanDirectory::Matches::DirectoryStatistics: counts from one directory walk

/// Counts from one directory walk.
#[derive(Debug, Clone)]
pub struct MatchesDirectoryStatistics {
	/// Number of regular files encountered.
	pub file_count: u64,

	/// Number of directories encountered.
	pub directory_count: u64,

	/// Number of entries whose path has a component starting with `.`.
	pub hidden_count: u64,

	/// Total size of regular files in bytes.
	pub total_size: u64,
}

/// Validates one directory statistics row body.
fn Validate_DirectoryStatistics(
	_Body: &MatchesDirectoryStatistics,
) -> Result<(), String> {
	Ok(())
}

// Kind subject for one directory statistics row.
Common::Define_Notice_Kind!(
	DirectoryStatisticsKind,
	"AirIndexingDirectoryStatistics",
	MatchesDirectoryStatistics,
	Columns = ["file_count", "directory_count", "hidden_count", "total_size"],
	Validate = Validate_DirectoryStatistics
);

/// Canonical Container row for one directory walk statistics snapshot.
pub type DirectoryStatisticsRow =
	Common::Notice::Container<DirectoryStatisticsKind>;

impl MatchesDirectoryStatistics {
	/// Stable NoticeID for one directory statistics row.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingDirectoryStatistics:Directory")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> DirectoryStatisticsRow {
		DirectoryStatisticsRow::From_Body(self.Notice_ID(), self)
	}
}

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

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	dev_log,
};
