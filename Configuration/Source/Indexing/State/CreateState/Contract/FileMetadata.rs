//! # LibraryAir::Indexing::State::CreateState::Contract::FileMetadata: one indexed file's metadata and extraction summary

/// One indexed file's metadata and extraction summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractFileMetadata {
	/// File path.
	pub path: PathBuf,

	/// File size in bytes.
	pub size: u64,

	/// Last modification timestamp.
	pub modified: chrono::DateTime<chrono::Utc>,

	/// MIME type.
	pub mime_type: String,

	/// Detected programming language.
	pub language: Option<String>,

	/// Line count for text files.
	pub line_count: Option<u32>,

	/// SHA-256 checksum for change detection.
	pub checksum: String,

	/// Whether the file is a symbolic link.
	pub is_symlink: bool,

	/// File permissions (format: `rwxrwxrwx`).
	pub permissions: String,

	/// File encoding (UTF-8, ASCII, etc.).
	pub encoding: Option<String>,

	/// Last indexed timestamp.
	pub indexed_at: chrono::DateTime<chrono::Utc>,

	/// Number of symbols extracted.
	pub symbol_count: u32,
}

/// Validates one indexed file metadata row body.
fn Validate_FileMetadata(Body: &ContractFileMetadata) -> Result<(), String> {
	if Body.path.as_os_str().is_empty() {
		return Err(String::from(
			"AirIndexingFileMetadata needs a non-empty path",
		));
	}

	Ok(())
}

// Kind subject for one indexed file metadata row.
Common::Define_Notice_Kind!(
	FileMetadataKind,
	"AirIndexingFileMetadata",
	ContractFileMetadata,
	Columns = [
		"path",
		"size",
		"modified",
		"mime_type",
		"language",
		"line_count",
		"checksum",
		"is_symlink",
		"permissions",
		"encoding",
		"indexed_at",
		"symbol_count"
	],
	Validate = Validate_FileMetadata
);

/// Canonical Container row for one indexed file metadata record.
pub type FileMetadataRow = Common::Notice::Container<FileMetadataKind>;

impl ContractFileMetadata {
	/// Stable NoticeID for one file metadata row: its file path.
	pub fn Notice_ID(&self) -> String {
		format!("AirIndexingFileMetadata:{}", self.path.display())
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> FileMetadataRow {
		FileMetadataRow::From_Body(self.Notice_ID(), self)
	}
}

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
