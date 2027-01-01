//! # LibraryAir::Indexing::Store::StoreEntry: persist the file index
//!
//! ## Contract
//!
//! - `SaveIndex(<Directory>, &FileIndex) -> Result<()>`: serialises the index
//!   to `file_index.json` through a temp file and rename.
//! - `LoadIndex(<Directory>) -> Result<FileIndex>`: parses `file_index.json`
//!   and refuses a missing version or checksum or a checksum mismatch.
//! - `LoadOrCreateIndex(<Directory>) -> Result<FileIndex>`: loads the file, or
//!   backs it up and returns a new empty index when loading fails or the file
//!   is absent.
//! - `LoadIndexWithRecovery(<Directory>, <MaxRetries>) -> Result<FileIndex>`:
//!   retries `LoadOrCreateIndex` up to `MaxRetries` times with linear backoff.
//! - `EnsureIndexDirectory`, `BackupCorruptedIndex`, `CleanupOldBackups`,
//!   `ValidateIndexFormat`, `IndexFileExists`, `GetIndexFileSize` and
//!   `GetIndexFilePath`: directory, backup and file inspection helpers.
//! - Refuses a corrupt or tampered index file: `LoadIndex` returns
//!   `AirError::Serialization` when the version or checksum is missing or the
//!   checksum does not match (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `LoadOrCreateIndex` does not return the load error: it backs up the
//!   corrupt file, logs a warning and returns an empty index, so a caller
//!   cannot tell a fresh index from a recovered one.
//! - `CleanupOldBackups` keeps `keep_count` newest backups by modification
//!   time; removal failures are logged, not returned.
//! - `ValidateIndexFormat` checks only JSON syntax, not the checksum, and
//!   `IndexFileExists` checks only existence and metadata access.

#[path = "StoreEntry/Save.rs"]
pub mod Save;

#[path = "StoreEntry/Load.rs"]
pub mod Load;

use std::path::{Path, PathBuf};

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::FileIndex::{ContractFileIndex as FileIndexBody, FileIndexRow as FileIndex},
	Result,
	dev_log,
};
