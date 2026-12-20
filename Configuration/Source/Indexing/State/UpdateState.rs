//! # Air::Indexing::State::UpdateState: update index state
//!
//! ## Contract
//!
//! - `AddFileToIndex(&mut FileIndex, <Path>, <Metadata>, <Symbols>) ->
//!   Result<()>`: inserts the metadata and replaces `file_symbols` for the
//!   path, appending each symbol to `symbol_index`.
//! - `RemoveFileFromIndex(&mut FileIndex, <Path>) -> Result<()>`: removes the
//!   path from `files`, `file_symbols`, `symbol_index` locations and
//!   `content_index`; `RemoveFilesFromIndex` repeats it for a slice.
//! - `UpdateIndexMetadata(&mut FileIndex) -> Result<()>`: stamps the current
//!   time and generated version and recomputes the checksum.
//! - `UpdateFileMetadata`, `UpdateFileSymbols`: replace metadata or symbols for
//!   an existing file; `UpdateContentIndex` replaces the file's tokens in
//!   `content_index` (tokens longer than two characters only).
//! - `CleanupOrphanedEntries(&mut FileIndex) -> Result<u32>`: drops empty
//!   `content_index` and `symbol_index` entries and returns the count.
//! - `MergeIndexes(&mut FileIndex, <Source>) -> Result<u32>`: adds files not
//!   already present, appends content and symbol entries, and updates metadata;
//!   returns the number of new files.
//! - `ValidateIndexConsistency(&FileIndex) -> Result<()>`: refuses any
//!   `content_index`, `symbol_index` or `file_symbols` entry that names a file
//!   absent from `files`.
//! - `GetIndexSizeEstimate` and `NeedsUpdate`: rough byte estimate and age
//!   check.
//! - Refuses metadata or symbol updates for a file not in `files`:
//!   `UpdateFileMetadata` and `UpdateFileSymbols` return `AirError::Internal`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - No file or disk I/O is performed here; the `Result` returns are `Ok`
//!   except for the two update guards and consistency failures.
//! - `AddFileToIndex` does not remove the path's old locations from
//!   `symbol_index`, so re-adding a file with symbols can leave stale locations
//!   there.
//! - `MergeIndexes` appends `content_index` and `symbol_index` entries
//!   unconditionally, so merging the same source twice duplicates them.
//! - `ValidateIndexConsistency` checks only dangling references from the three
//!   secondary maps into `files`, not the reverse.
//! - `NeedsUpdate` uses the absolute age, so a future `last_updated` also
//!   counts as aged.

use std::path::PathBuf;

use crate::{
	AirError,
	Indexing::State::CreateState::{
		FileIndex,
		FileMetadata,
		SymbolInfo,
		SymbolLocation,
	},
	Result,
};

/// Insert a file's metadata, replace its `file_symbols` entry and append its
/// symbols to `symbol_index`.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn AddFileToIndex(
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

/// Remove a file from `files`, `file_symbols`, `symbol_index` locations and
/// `content_index`.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn RemoveFileFromIndex(
	index:&mut FileIndex,

	file_path:&PathBuf,
) -> Result<()> {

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

/// Call `RemoveFileFromIndex` for each path in order.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn RemoveFilesFromIndex(
	index:&mut FileIndex,

	file_paths:&[PathBuf],
) -> Result<()> {

	for file_path in file_paths {
		RemoveFileFromIndex(index, file_path)?;
	}

	Ok(())
}

/// Set `last_updated` to now, regenerate `index_version` and recompute
/// `index_checksum`.
///
/// # Errors
///
/// Propagates `CalculateIndexChecksum`, which never fails.
pub fn UpdateIndexMetadata(index:&mut FileIndex) -> Result<()> {

	use crate::Indexing::State::CreateState::{
		CalculateIndexChecksum,
		GenerateIndexVersion,
	};

	index.last_updated = chrono::Utc::now();

	index.index_version = GenerateIndexVersion();

	index.index_checksum = CalculateIndexChecksum(index)?;

	Ok(())
}

/// Replace the metadata for a file already present in `files`.
///
/// # Errors
///
/// Returns `AirError::Internal` when the file is not in `files`.
pub fn UpdateFileMetadata(
	index:&mut FileIndex,

	file_path:&PathBuf,

	metadata:FileMetadata,
) -> Result<()> {

	A!(Guard(
		index.files.contains_key(file_path),

		AirError::Internal(format!(
			"Cannot update metadata for file not in index: {}",

			file_path.display()
		))
	));

	index.files.insert(file_path.clone(), metadata);

	Ok(())
}

/// Replace a file's symbols, removing its old locations from `symbol_index`
/// by the names recorded in `file_symbols`, then appending the new ones.
///
/// # Errors
///
/// Returns `AirError::Internal` when the file is not in `files`.
pub fn UpdateFileSymbols(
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

/// Remove the file from every `content_index` entry, then add each token
/// longer than two characters to its entry.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn UpdateContentIndex(
	index:&mut FileIndex,

	file_path:&PathBuf,

	tokens:Vec<String>,
) -> Result<()> {

	// Remove file from existing content index entries
	for (_, files) in index.content_index.iter_mut() {
		files.retain(|p| p != file_path);
	}

	// Add new tokens
	for token in tokens {
		if token.len() > 2 {
			// Only index tokens longer than 2 characters
			index
				.content_index
				.entry(token)
				.or_insert_with(Vec::new)
				.push(file_path.clone());
		}
	}

	Ok(())
}

/// Drop `content_index` and `symbol_index` entries whose value vector is
/// empty and return how many entries were removed.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the index mutation surface.
pub fn CleanupOrphanedEntries(index:&mut FileIndex) -> Result<u32> {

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

/// Add files absent from `Target`, append `content_index` and
/// `symbol_index` entries, fill missing `file_symbols` entries, update
/// metadata and return the number of new files.
///
/// # Errors
///
/// Propagates `UpdateIndexMetadata`, which never fails.
pub fn MergeIndexes(Target:&mut FileIndex, source:FileIndex) -> Result<u32> {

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

/// Verify that every file named by `content_index`, `symbol_index` and
/// `file_symbols` exists in `files`.
///
/// # Errors
///
/// Returns `AirError::Internal` naming the first dangling reference found.
pub fn ValidateIndexConsistency(index:&FileIndex) -> Result<()> {

	// Check that all files in content_index exist in files
	for (_, files) in &index.content_index {
		for file_path in files {
			A!(Guard(
				index.files.contains_key(file_path),

				AirError::Internal(format!(
					"Content index references non-existent file: {}",

					file_path.display()
				))
			));
		}
	}

	// Check that all files in symbol_index exist in files
	for (_, locations) in &index.symbol_index {
		for location in locations {
			A!(Guard(
				index.files.contains_key(&location.file_path),

				AirError::Internal(format!(
					"Symbol index references non-existent file: {}",

					location.file_path.display()
				))
			));
		}
	}

	// Check that all files in file_symbols exist in files
	for (file_path, _) in &index.file_symbols {
		A!(Guard(
			index.files.contains_key(file_path),

			AirError::Internal(format!(
				"File symbols references non-existent file: {}",

				file_path.display()
			))
		));
	}

	Ok(())
}

/// Estimate the index's in-memory size from key lengths and struct sizes,
/// ignoring heap contents and map overhead.
pub fn GetIndexSizeEstimate(index:&FileIndex) -> usize {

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

/// Return whether the absolute age of `last_updated` is at least
/// `max_age_minutes`.
pub fn NeedsUpdate(index:&FileIndex, max_age_minutes:u64) -> bool {

	let age_minutes =
		(chrono::Utc::now() - index.last_updated).num_minutes().abs() as u64;

	age_minutes >= max_age_minutes
}
