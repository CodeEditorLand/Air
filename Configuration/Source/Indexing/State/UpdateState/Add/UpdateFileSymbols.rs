//! # LibraryAir::Indexing::State::UpdateState::Add::UpdateFileSymbols: replace a file's symbols, removing its old locations from `symbol_index` by the names recorded in `file_symbols`, then appending the new ones

/// Replace a file's symbols, removing its old locations from `symbol_index`
/// by the names recorded in `file_symbols`, then appending the new ones.
///
/// # Errors
///
/// Returns `AirError::Internal` when the file is not in `files`.
pub fn Fn(
	index: &mut FileIndex,

	file_path: &PathBuf,

	symbols: Vec<SymbolInfo>,
) -> Result<()> {
	A!(Guard(
		index.Body.files.contains_key(file_path),
		AirError::Internal(format!(
			"Cannot update symbols for file not in index: {}",
			file_path.display()
		))
	));

	// Remove old symbols from symbol index
	match index.Body.file_symbols.get(file_path) {
		Some(old_symbols) => {
			for old_symbol in old_symbols {
				match index.Body.symbol_index.get_mut(&old_symbol.Body.name) {
					Some(locations) => {
						locations
							.retain(|loc| loc.Body.file_path != *file_path);
					},

					None => {},
				}
			}
		},

		None => {},
	}

	// Add new symbols
	index.Body.file_symbols.insert(file_path.clone(), symbols.clone());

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
