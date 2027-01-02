//! # LibraryAir::Indexing::State::UpdateState::Update::CleanupOrphanedEntries: drop `content_index` and `symbol_index` entries whose value vector is empty and return how many entries were removed

/// Drop `content_index` and `symbol_index` entries whose value vector is
/// empty and return how many entries were removed.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(index: &mut FileIndex) -> Result<u32> {
	let mut removed_count = 0;

	// Clean up content index entries with no files
	let orphaned_tokens: Vec<_> = index
		.Body
		.content_index
		.iter()
		.filter(|(_, files)| files.is_empty())
		.map(|(token, _)| token.clone())
		.collect();

	for token in orphaned_tokens {
		index.Body.content_index.remove(&token);

		removed_count += 1;
	}

	// Clean up symbol index entries with no locations
	let orphaned_symbols: Vec<_> = index
		.Body
		.symbol_index
		.iter()
		.filter(|(_, locations)| locations.is_empty())
		.map(|(symbol, _)| symbol.clone())
		.collect();

	for symbol in orphaned_symbols {
		index.Body.symbol_index.remove(&symbol);

		removed_count += 1;
	}

	Ok(removed_count)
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
