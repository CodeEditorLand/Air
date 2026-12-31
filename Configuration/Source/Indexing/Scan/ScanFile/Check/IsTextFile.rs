/// Return whether the MIME type starts with `text/` or names JSON, XML,
/// YAML or TOML, or a language was detected.
pub fn Fn(metadata:&FileMetadata) -> bool {
	metadata.mime_type.starts_with("text/")
		|| metadata.mime_type.contains("json")
		|| metadata.mime_type.contains("xml")
		|| metadata.mime_type.contains("yaml")
		|| metadata.mime_type.contains("toml")
		|| metadata.language.is_some()
}

use crate::Indexing::State::CreateState::Contract::FileMetadata::ContractFileMetadata as FileMetadata;
