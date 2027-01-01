//! # LibraryAir::Indexing::State::UpdateState: update index state
//!
//! ## Contract
//!
//! - `AddFileToIndex(&mut FileIndexRow, <Path>, <Metadata>, <Symbols>) ->
//!   Result<()>`: inserts the metadata and replaces `file_symbols` for the
//!   path, appending each symbol to `symbol_index`.
//! - `RemoveFileFromIndex(&mut FileIndexRow, <Path>) -> Result<()>`: removes
//!   the path from `files`, `file_symbols`, `symbol_index` locations and
//!   `content_index`; `RemoveFilesFromIndex` repeats it for a slice.
//! - `UpdateIndexMetadata(&mut FileIndexRow) -> Result<()>`: stamps the current
//!   time and generated version and recomputes the checksum.
//! - `UpdateFileMetadata`, `UpdateFileSymbols`: replace metadata or symbols for
//!   an existing file; `UpdateContentIndex` replaces the file's tokens in
//!   `content_index` (tokens longer than two characters only).
//! - `CleanupOrphanedEntries(&mut FileIndexRow) -> Result<u32>`: drops empty
//!   `content_index` and `symbol_index` entries and returns the count.
//! - `MergeIndexes(&mut FileIndexRow, <Source>) -> Result<u32>`: adds files not
//!   already present, appends content and symbol entries, and updates metadata;
//!   returns the number of new files.
//! - `ValidateIndexConsistency(&FileIndexRow) -> Result<()>`: refuses any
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

#[path = "UpdateState/Add.rs"]
pub mod Add;

#[path = "UpdateState/Update.rs"]
pub mod Update;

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
