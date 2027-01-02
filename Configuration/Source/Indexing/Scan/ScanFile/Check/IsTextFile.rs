//! # LibraryAir::Indexing::Scan::ScanFile::Check::IsTextFile: return whether the MIME type starts with `text/` or names JSON, XML, YAML or TOML, or a language was detected

/// Return whether the MIME type starts with `text/` or names JSON, XML,
/// YAML or TOML, or a language was detected.
pub fn Fn(metadata: &FileMetadata) -> bool {
	metadata.Body.mime_type.starts_with("text/")
		|| metadata.Body.mime_type.contains("json")
		|| metadata.Body.mime_type.contains("xml")
		|| metadata.Body.mime_type.contains("yaml")
		|| metadata.Body.mime_type.contains("toml")
		|| metadata.Body.language.is_some()
}

use crate::Indexing::State::CreateState::Contract::FileMetadata::{
	ContractFileMetadata as FileMetadataBody,
	FileMetadataRow as FileMetadata,
};
