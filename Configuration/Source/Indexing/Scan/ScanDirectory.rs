//! # LibraryAir::Indexing::Scan::ScanDirectory: recursive directory scan
//!
//! ## Contract
//!
//! - `ScanDirectory(<Path>, <Patterns>, <Config>, <MaxParallel>) ->
//!   Result<(Vec<PathBuf>, ScanDirectoryResult)>`: expands and checks the
//!   directory, walks it with `ignore::WalkBuilder` at depth 10 with hidden
//!   entries included and symlinks not followed, skips symlink files, then
//!   validates candidates in blocking tasks: rejects files over
//!   `MaxFileSizeMb`, names not matching `Patterns` (or `Config.FileTypes` when
//!   `Patterns` is empty) and unreadable files; per-file failures are counted,
//!   not returned.
//! - `ScanAndRemoveDeleted(&mut FileIndex, <Directory>) -> Result<u32>`:
//!   removes indexed files under `<Directory>` that no longer exist from
//!   `files`, `file_symbols`, `symbol_index` and `content_index`, returning the
//!   count; an existence-check error is treated as still existing.
//! - `ScanDirectoriesParallel(<Directories>, <Patterns>, <Config>,
//!   <MaxParallel>) -> Result<(Vec<PathBuf>, ScanDirectoryResult)>`: runs
//!   `ScanDirectory` per directory under a semaphore and logs each failure as
//!   an error count.
//! - `GetDirectoryStatistics(<Path>, <MaxDepth>) ->
//!   Result<DirectoryStatistics>`: walks the directory with hidden entries
//!   skipped, counting files, directories, hidden entries and total bytes.
//! - `MatchesPatterns`, `MatchesPattern` and `GetDefaultExcludePatterns`:
//!   filename pattern helpers; `GetDefaultExcludePatterns` returns
//!   `Common::Probe::Ignore::Scan` as owned strings, never a local list.
//! - Refuses a missing or non-directory path and an unreadable directory:
//!   guards return `AirError::FileSystem` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - No canonicalisation or `..` traversal check is done here; recursion is
//!   bounded by the fixed depth 10 and `follow_links(false)`.
//! - Include matching is against the file name only; a `*.ext` pattern tests
//!   `ends_with(ext)` with no dot boundary, and `GetDefaultExcludePatterns` is
//!   not consulted by `ScanDirectory` (the `ignore` walker's own ignore rules
//!   apply).
//! - `ScanDirectoriesParallel` with `MaxParallel` 0 creates a zero-permit
//!   semaphore and waits forever on the first acquire.
//! - `ScanDirectoriesParallel` and `ScanAndRemoveDeleted` never return `Err`;
//!   per-directory failures are logged and counted.
//! - `GetDirectoryStatistics` ignores metadata errors and sets `hidden(true)`
//!   on the walker, so hidden entries are skipped and `hidden_count` normally
//!   stays 0.

#[path = "ScanDirectory/Scan.rs"]
pub mod Scan;

#[path = "ScanDirectory/Matches.rs"]
pub mod Matches;

use std::{
	path::Path,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU32, Ordering},
	},
};

use futures::StreamExt;
use tokio::sync::Semaphore;

use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;

pub use Scan::Verdict;
