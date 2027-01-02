//! # LibraryAir::Indexing::Scan::ScanFile::Check::IsBinaryFile: return whether the file is not text, or its MIME type is `application/octet-stream`, `application/zip`, `application/x-tar`, `application/x-gzip` or `application/x-bzip2`

/// Return whether the file is not text, or its MIME type is
/// `application/octet-stream`, `application/zip`, `application/x-tar`,
/// `application/x-gzip` or `application/x-bzip2`.
pub fn Fn(metadata: &FileMetadata) -> bool {
	!IsTextFile(metadata)
		|| metadata.Body.mime_type == "application/octet-stream"
		|| metadata.Body.mime_type == "application/zip"
		|| metadata.Body.mime_type == "application/x-tar"
		|| metadata.Body.mime_type == "application/x-gzip"
		|| metadata.Body.mime_type == "application/x-bzip2"
}

use crate::Indexing::{
	Scan::ScanFile::Check::IsTextFile::Fn as IsTextFile,
	State::CreateState::Contract::FileMetadata::{
		ContractFileMetadata as FileMetadataBody,
		FileMetadataRow as FileMetadata,
	},
};
