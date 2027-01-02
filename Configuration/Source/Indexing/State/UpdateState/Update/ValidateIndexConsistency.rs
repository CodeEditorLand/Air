//! # LibraryAir::Indexing::State::UpdateState::Update::ValidateIndexConsistency: verify that every file named by `content_index`, `symbol_index` and `file_symbols` exists in `files`

/// Verify that every file named by `content_index`, `symbol_index` and
/// `file_symbols` exists in `files`.
///
/// # Errors
///
/// Returns `AirError::Internal` naming the first dangling reference found.
pub fn Fn(index: &FileIndex) -> Result<()> {
	// Check that all files in content_index exist in files
	for (_, files) in &index.Body.content_index {
		for file_path in files {
			A!(Guard(
				index.Body.files.contains_key(file_path),
				AirError::Internal(format!(
					"Content index references non-existent file: {}",
					file_path.display()
				))
			));
		}
	}

	// Check that all files in symbol_index exist in files
	for (_, locations) in &index.Body.symbol_index {
		for location in locations {
			A!(Guard(
				index.Body.files.contains_key(&location.Body.file_path),
				AirError::Internal(format!(
					"Symbol index references non-existent file: {}",
					location.Body.file_path.display()
				))
			));
		}
	}

	// Check that all files in file_symbols exist in files
	for (file_path, _) in &index.Body.file_symbols {
		A!(Guard(
			index.Body.files.contains_key(file_path),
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
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
		SymbolInfo::{
			ContractSymbolInfo as SymbolInfoBody,
			SymbolInfoRow as SymbolInfo,
		},
		SymbolLocation::{
			ContractSymbolLocation as SymbolLocationBody,
			SymbolLocationRow as SymbolLocation,
		},
	},
	Result,
};
