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

use std::path::PathBuf;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
		FileIndex::Struct as FileIndex,
		FileMetadata::Struct as FileMetadata,
		SymbolInfo::Struct as SymbolInfo,
		SymbolLocation::Struct as SymbolLocation,
	},
	Result,
};
