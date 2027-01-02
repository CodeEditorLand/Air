//! # LibraryAir::Indexing::State::UpdateState::Add::RemoveFileFromIndex: remove a file from `files`, `file_symbols`, `symbol_index` locations and `content_index`

/// Remove a file from `files`, `file_symbols`, `symbol_index` locations and
/// `content_index`.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(index: &mut FileIndex, file_path: &PathBuf) -> Result<()> {
	// Remove from files index
	index.Body.files.remove(file_path);

	// Remove from file_symbols
	index.Body.file_symbols.remove(file_path);

	// Remove from symbol index
	for (_, locations) in index.Body.symbol_index.iter_mut() {
		locations.retain(|loc| loc.Body.file_path != *file_path);
	}

	// Remove from content index
	for (_, files) in index.Body.content_index.iter_mut() {
		files.retain(|p| p != file_path);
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
