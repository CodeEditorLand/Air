//! # LibraryAir::Indexing::Store::UpdateIndex: incremental index updates
//!
//! ## Contract
//!
//! - `UpdateSingleFile(&mut FileIndex, <Path>, <Config>) ->
//!   Result<Option<FileMetadata>>`: removes a missing file and returns `None`;
//!   otherwise compares the on-disk checksum with the indexed one, returns the
//!   existing metadata when unchanged, or re-scans, replaces the entry and
//!   updates index metadata.
//! - `UpdateFileContent(&mut FileIndex, <Path>, &FileMetadata) -> Result<()>`:
//!   for `text/` or JSON MIME types, replaces the file's `content_index`
//!   entries with tokens longer than two characters.
//! - `UpdateFilesBatch(&mut FileIndex, <Paths>, <Config>) ->
//!   Result<UpdateBatchResult>`: applies `UpdateSingleFile` per path, counting
//!   updates, removals and logged failures, then updates metadata.
//! - `ProcessWatcherEvent(&mut FileIndex, <Event>, <Config>) ->
//!   Result<WatcherEventResult>`: maps create, modify and remove file events to
//!   `UpdateSingleFile` or `RemoveFileFromIndex`, counting successes.
//! - `CleanupRemovedFiles(&mut FileIndex) -> Result<u32>`: removes indexed
//!   paths that no longer exist and updates metadata.
//! - `RebuildIndex(&mut FileIndex, <Directories>, <Patterns>, <Config>) ->
//!   Result<UpdateBatchResult>`: clears the index, scans the directories and
//!   re-indexes files under `MaxParallelIndexing` permits.
//! - `ValidateAndRepairIndex(&mut FileIndex) -> Result<RepairResult>`: logs a
//!   consistency error, removes empty index entries and updates metadata.
//!
//! ## Limits
//!
//! - Nothing here writes the index to disk; callers persist it separately.
//! - `ProcessWatcherEvent` ignores `UpdateSingleFile` errors and counts a
//!   `Create` or `Modify` that removed a missing file (`Ok(None)`) as updated.
//! - `RebuildIndex` logs per-file failures but reports only
//!   `scan_result.Body.errors` in `error_count`, and waits forever on the
//!   semaphore when `MaxParallelIndexing` is 0.
//! - `ValidateAndRepairIndex` does not repair dangling references: it logs a
//!   consistency error, increments `repaired_files` once, and only drops empty
//!   map entries.
//! - `UpdateFileContent` pushes the file path once per occurrence of a token,
//!   so a token repeated in one file yields duplicate paths.
//! - A read error during `UpdateSingleFile`'s checksum comparison is treated as
//!   empty content.

#[path = "UpdateIndex/Update.rs"]
pub mod Update;

#[path = "UpdateIndex/Watcher.rs"]
pub mod Watcher;

use std::{path::PathBuf, sync::Arc, time::Duration};

use futures::StreamExt;
use tokio::{sync::Semaphore, time::Instant};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::{
		FileIndex::{ContractFileIndex as FileIndexBody, FileIndexRow as FileIndex},
		FileMetadata::{ContractFileMetadata as FileMetadataBody, FileMetadataRow as FileMetadata},
	},
	Result,
	dev_log,
};
