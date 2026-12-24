/// Drop `content_index` and `symbol_index` entries whose value vector is
/// empty and return how many entries were removed.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn Fn(index:&mut FileIndex) -> Result<u32> {
	let mut removed_count = 0;

	// Clean up content index entries with no files
	let orphaned_tokens:Vec<_> = index
		.content_index
		.iter()
		.filter(|(_, files)| files.is_empty())
		.map(|(token, _)| token.clone())
		.collect();

	for token in orphaned_tokens {
		index.content_index.remove(&token);

		removed_count += 1;
	}

	// Clean up symbol index entries with no locations
	let orphaned_symbols:Vec<_> = index
		.symbol_index
		.iter()
		.filter(|(_, locations)| locations.is_empty())
		.map(|(symbol, _)| symbol.clone())
		.collect();

	for symbol in orphaned_symbols {
		index.symbol_index.remove(&symbol);

		removed_count += 1;
	}

	Ok(removed_count)
}

use std::path::PathBuf;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolLocation::Struct as SymbolLocation;
use crate::Result;
