/// Return whether the file is not text, or its MIME type is
/// `application/octet-stream`, `application/zip`, `application/x-tar`,
/// `application/x-gzip` or `application/x-bzip2`.
pub fn Fn(metadata:&FileMetadata) -> bool {
	!IsTextFile(metadata)
		|| metadata.mime_type == "application/octet-stream"
		|| metadata.mime_type == "application/zip"
		|| metadata.mime_type == "application/x-tar"
		|| metadata.mime_type == "application/x-gzip"
		|| metadata.mime_type == "application/x-bzip2"
}

use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::Scan::ScanFile::Check::IsTextFile::Fn as IsTextFile;
