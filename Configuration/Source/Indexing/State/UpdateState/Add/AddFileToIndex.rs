//! # LibraryAir::Indexing::State::UpdateState::Add::AddFileToIndex: insert a file's metadata, replace its `file_symbols` entry and append its symbols to `symbol_index`

/// Insert a file's metadata, replace its `file_symbols` entry and append its
/// symbols to `symbol_index`.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(
	index: &mut FileIndex,

	file_path: PathBuf,

	metadata: FileMetadata,

	symbols: Vec<SymbolInfo>,
) -> Result<()> {
	// Check if file already exists and update accordingly
	let is_new = !index.Body.files.contains_key(&file_path);

	// Add or update file metadata
	index.Body.files.insert(file_path.clone(), metadata.clone());

	// Update symbol index
	if is_new {
		// Clear old symbols for this file if any
		index.Body.file_symbols.remove(&file_path);
	}

	// Add new symbols
	index.Body.file_symbols.insert(file_path.clone(), symbols.clone());

	// Update symbol index for cross-referencing
	for symbol in symbols {
		index
			.Body
			.symbol_index
			.entry(symbol.Body.name.clone())
			.or_insert_with(Vec::new)
			.push(
				SymbolLocationBody {
					file_path: file_path.clone(),
					line: symbol.Body.line,
					symbol,
				}
				.Into_Row(),
			);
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
