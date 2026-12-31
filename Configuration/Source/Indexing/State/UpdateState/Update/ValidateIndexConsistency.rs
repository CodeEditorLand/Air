/// Verify that every file named by `content_index`, `symbol_index` and
/// `file_symbols` exists in `files`.
///
/// # Errors
///
/// Returns `AirError::Internal` naming the first dangling reference found.
pub fn Fn(index:&FileIndex) -> Result<()> {
	// Check that all files in content_index exist in files
	for (_, files) in &index.content_index {
		for file_path in files {
			A!(Guard(
				index.files.contains_key(file_path),
				AirError::Internal(format!(
					"Content index references non-existent file: {}",
					file_path.display()
				))
			));
		}
	}

	// Check that all files in symbol_index exist in files
	for (_, locations) in &index.symbol_index {
		for location in locations {
			A!(Guard(
				index.files.contains_key(&location.file_path),
				AirError::Internal(format!(
					"Symbol index references non-existent file: {}",
					location.file_path.display()
				))
			));
		}
	}

	// Check that all files in file_symbols exist in files
	for (file_path, _) in &index.file_symbols {
		A!(Guard(
			index.files.contains_key(file_path),
			AirError::Internal(format!(
				"File symbols references non-existent file: {}",
				file_path.display()
			))
		));
	}

	Ok(())
}

use std::path::PathBuf;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
		FileIndex::ContractFileIndex as FileIndex,
		FileMetadata::ContractFileMetadata as FileMetadata,
		SymbolInfo::ContractSymbolInfo as SymbolInfo,
		SymbolLocation::ContractSymbolLocation as SymbolLocation,
	},
	Result,
};
