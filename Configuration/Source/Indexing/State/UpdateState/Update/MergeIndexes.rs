//! # LibraryAir::Indexing::State::UpdateState::Update::MergeIndexes: add files absent from `Target`, append `content_index` and `symbol_index` entries, fill missing `file_symbols` entries, update metadata and return the number of new files

/// Add files absent from `Target`, append `content_index` and
/// `symbol_index` entries, fill missing `file_symbols` entries, update
/// metadata and return the number of new files.
///
/// # Errors
///
/// Propagates `UpdateIndexMetadata`, which never fails.
pub fn Fn(Target: &mut FileIndex, source: FileIndex) -> Result<u32> {
	let mut merged_files = 0;

	// Merge files
	for (path, metadata) in source.Body.files {
		if !Target.Body.files.contains_key(&path) {
			Target.Body.files.insert(path.clone(), metadata);

			merged_files += 1;
		}
	}

	// Merge content index
	for (token, mut files) in source.Body.content_index {
		Target
			.Body
			.content_index
			.entry(token)
			.or_insert_with(Vec::new)
			.append(&mut files);
	}

	// Merge symbol index
	for (symbol, mut locations) in source.Body.symbol_index {
		Target
			.Body
			.symbol_index
			.entry(symbol)
			.or_insert_with(Vec::new)
			.append(&mut locations);
	}

	// Merge file symbols
	for (path, symbols) in source.Body.file_symbols {
		if !Target.Body.file_symbols.contains_key(&path) {
			Target.Body.file_symbols.insert(path, symbols);
		}
	}

	// Update metadata
	UpdateIndexMetadata(Target)?;

	Ok(merged_files)
}

use std::path::PathBuf;

use crate::{
	AirError,
	Indexing::State::{
		CreateState::Contract::{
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
		UpdateState::Add::UpdateIndexMetadata::Fn as UpdateIndexMetadata,
	},
	Result,
};
