//! # LibraryAir::Indexing::Scan::ScanDirectory::Scan::ScanDirectoryResult: counters from one directory scan

/// Counters from one directory scan.
#[derive(Debug, Clone)]
pub struct ScanScanDirectoryResult {
	/// Number of files accepted for indexing.
	pub files_found: u32,

	/// Number of files skipped due to patterns or size.
	pub files_skipped: u32,

	/// Number of errors encountered.
	pub errors: u32,

	/// Total size of accepted files in bytes.
	pub total_size: u64,
}

/// Validates one directory scan result row body.
fn Validate_ScanDirectoryResult(
	_Body: &ScanScanDirectoryResult,
) -> Result<(), String> {
	Ok(())
}

// Kind subject for one directory scan result row.
Common::Define_Notice_Kind!(
	ScanDirectoryResultKind,
	"AirIndexingScanDirectoryResult",
	ScanScanDirectoryResult,
	Columns = ["files_found", "files_skipped", "errors", "total_size"],
	Validate = Validate_ScanDirectoryResult
);

/// Canonical Container row for one directory scan result.
pub type ScanDirectoryResultRow =
	Common::Notice::Container<ScanDirectoryResultKind>;

impl ScanScanDirectoryResult {
	/// Stable NoticeID for one directory scan result row.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingScanDirectoryResult:Directory")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> ScanDirectoryResultRow {
		ScanDirectoryResultRow::From_Body(self.Notice_ID(), self)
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
