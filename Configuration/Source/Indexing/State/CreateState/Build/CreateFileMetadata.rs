//! # LibraryAir::Indexing::State::CreateState::Build::CreateFileMetadata: build a `FileMetadataRow` from its fields, stamping `indexed_at` with the current time

/// Build a `FileMetadataRow` from its fields, stamping `indexed_at` with the
/// current time.
pub fn Fn(
	path: PathBuf,

	size: u64,

	modified: chrono::DateTime<chrono::Utc>,

	mime_type: String,

	language: Option<String>,

	line_count: Option<u32>,

	checksum: String,

	is_symlink: bool,

	permissions: String,

	encoding: Option<String>,

	symbol_count: u32,
) -> FileMetadata {
	FileMetadataBody {
		checksum,

		encoding,

		indexed_at: chrono::Utc::now(),

		is_symlink,

		language,

		line_count,

		mime_type,

		modified,

		path,

		permissions,

		size,

		symbol_count,
	}
	.Into_Row()
}

use std::path::PathBuf;

use super::super::Contract::FileMetadata::{
	ContractFileMetadata as FileMetadataBody,
	FileMetadataRow as FileMetadata,
};
