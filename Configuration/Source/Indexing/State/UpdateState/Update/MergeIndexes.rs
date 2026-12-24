use std::path::PathBuf;
use crate::AirError;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolLocation::Struct as SymbolLocation;
use crate::Result;
use crate::Indexing::State::UpdateState::Add::UpdateIndexMetadata::Fn as UpdateIndexMetadata;

/// Add files absent from `Target`, append `content_index` and
/// `symbol_index` entries, fill missing `file_symbols` entries, update
/// metadata and return the number of new files.
///
/// # Errors
///
/// Propagates `UpdateIndexMetadata`, which never fails.
pub fn Fn(Target:&mut FileIndex, source:FileIndex) -> Result<u32> {
	let mut merged_files = 0;

	// Merge files
	for (path, metadata) in source.files {
		if !Target.files.contains_key(&path) {
			Target.files.insert(path.clone(), metadata);

			merged_files += 1;
		}
	}

	// Merge content index
	for (token, mut files) in source.content_index {
		Target
			.content_index
			.entry(token)
			.or_insert_with(Vec::new)
			.append(&mut files);
	}

	// Merge symbol index
	for (symbol, mut locations) in source.symbol_index {
		Target
			.symbol_index
			.entry(symbol)
			.or_insert_with(Vec::new)
			.append(&mut locations);
	}

	// Merge file symbols
	for (path, symbols) in source.file_symbols {
		if !Target.file_symbols.contains_key(&path) {
			Target.file_symbols.insert(path, symbols);
		}
	}

	// Update metadata
	UpdateIndexMetadata(Target)?;

	Ok(merged_files)
}
