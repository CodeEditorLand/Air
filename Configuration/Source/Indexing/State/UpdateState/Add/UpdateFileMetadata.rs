use std::path::PathBuf;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolLocation::Struct as SymbolLocation;
use crate::Result;

/// Replace the metadata for a file already present in `files`.
///
/// # Errors
///
/// Returns `AirError::Internal` when the file is not in `files`.
pub fn Fn(
	index:&mut FileIndex,

	file_path:&PathBuf,

	metadata:FileMetadata,
) -> Result<()> {
	A!(Guard(
		index.files.contains_key(file_path),
		AirError::Internal(format!(
			"Cannot update metadata for file not in index: {}",
			file_path.display()
		))
	));

	index.files.insert(file_path.clone(), metadata);

	Ok(())
}
