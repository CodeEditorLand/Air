/// Remove a file from `files`, `file_symbols`, `symbol_index` locations and
/// `content_index`.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(index:&mut FileIndex, file_path:&PathBuf) -> Result<()> {
	// Remove from files index
	index.files.remove(file_path);

	// Remove from file_symbols
	index.file_symbols.remove(file_path);

	// Remove from symbol index
	for (_, locations) in index.symbol_index.iter_mut() {
		locations.retain(|loc| loc.file_path != *file_path);
	}

	// Remove from content index
	for (_, files) in index.content_index.iter_mut() {
		files.retain(|p| p != file_path);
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
