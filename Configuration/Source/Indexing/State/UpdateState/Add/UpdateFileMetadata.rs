//! # LibraryAir::Indexing::State::UpdateState::Add::UpdateFileMetadata: replace the metadata for a file already present in `files`

/// Replace the metadata for a file already present in `files`.
///
/// # Errors
///
/// Returns `AirError::Internal` when the file is not in `files`.
pub fn Fn(
	index: &mut FileIndex,

	file_path: &PathBuf,

	metadata: FileMetadata,
) -> Result<()> {
	A!(Guard(
		index.Body.files.contains_key(file_path),
		AirError::Internal(format!(
			"Cannot update metadata for file not in index: {}",
			file_path.display()
		))
	));

	index.Body.files.insert(file_path.clone(), metadata);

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
