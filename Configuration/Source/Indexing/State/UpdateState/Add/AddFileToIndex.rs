use std::path::PathBuf;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolLocation::Struct as SymbolLocation;
use crate::Result;

/// Insert a file's metadata, replace its `file_symbols` entry and append its
/// symbols to `symbol_index`.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(
	index:&mut FileIndex,

	file_path:PathBuf,

	metadata:FileMetadata,

	symbols:Vec<SymbolInfo>,
) -> Result<()> {
	// Check if file already exists and update accordingly
	let is_new = !index.files.contains_key(&file_path);

	// Add or update file metadata
	index.files.insert(file_path.clone(), metadata.clone());

	// Update symbol index
	if is_new {
		// Clear old symbols for this file if any
		index.file_symbols.remove(&file_path);
	}

	// Add new symbols
	index.file_symbols.insert(file_path.clone(), symbols.clone());

	// Update symbol index for cross-referencing
	for symbol in symbols {
		index
			.symbol_index
			.entry(symbol.name.clone())
			.or_insert_with(Vec::new)
			.push(SymbolLocation {
				file_path:file_path.clone(),
				line:symbol.line,
				symbol,
			});
	}

	Ok(())
}
