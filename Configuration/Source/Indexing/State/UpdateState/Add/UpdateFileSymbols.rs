/// Replace a file's symbols, removing its old locations from `symbol_index`
/// by the names recorded in `file_symbols`, then appending the new ones.
///
/// # Errors
///
/// Returns `AirError::Internal` when the file is not in `files`.
pub fn Fn(
	index:&mut FileIndex,

	file_path:&PathBuf,

	symbols:Vec<SymbolInfo>,
) -> Result<()> {
	A!(Guard(
		index.files.contains_key(file_path),
		AirError::Internal(format!(
			"Cannot update symbols for file not in index: {}",
			file_path.display()
		))
	));

	// Remove old symbols from symbol index
	match index.file_symbols.get(file_path) {
		Some(old_symbols) => {
			for old_symbol in old_symbols {
				match index.symbol_index.get_mut(&old_symbol.name) {
					Some(locations) => {
						locations.retain(|loc| loc.file_path != *file_path);
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Add new symbols
	index.file_symbols.insert(file_path.clone(), symbols.clone());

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
