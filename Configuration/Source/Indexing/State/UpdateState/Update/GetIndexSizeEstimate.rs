/// Estimate the index's in-memory size from key lengths and struct sizes,
/// ignoring heap contents and map overhead.
pub fn Fn(index:&FileIndex) -> usize {
	let mut size = 0;

	// File metadata
	for (path, _metadata) in &index.files {
		size += path.as_os_str().len();

		size += std::mem::size_of::<FileMetadata>();
	}

	// Content index
	for (token, files) in &index.content_index {
		size += token.len();

		size += files.len() * std::mem::size_of::<PathBuf>();
	}

	// Symbol index
	for (symbol, locations) in &index.symbol_index {
		size += symbol.len();

		size += locations.len() * std::mem::size_of::<SymbolLocation>();
	}

	// File symbols
	for (path, symbols) in &index.file_symbols {
		size += path.as_os_str().len();

		size += symbols.len() * std::mem::size_of::<SymbolInfo>();
	}

	size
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
