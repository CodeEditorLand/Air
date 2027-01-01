//! # LibraryAir::Indexing::Scan::ScanDirectory: recursive directory scan
//!
//! ## Contract
//!
//! - `ScanDirectory(<Path>, <Patterns>, <Config>, <MaxParallel>,
//!   <ExcludePatterns>, <MaxDepth>) -> Result<(Vec<PathBuf>,
//!   ScanDirectoryResultRow)>`: expands and checks the directory, walks it with
//!   `ignore::WalkBuilder` at depth `<MaxDepth>` (`0` keeps the default bound
//!   of 10) with hidden entries included and symlinks not followed, prunes
//!   excluded directories, skips excluded and symlink files, then validates
//!   candidates in blocking tasks: rejects files over `MaxFileSizeMb`, names
//!   not matching `Patterns` (or `Config.FileTypes` when `Patterns` is empty)
//!   and unreadable files; per-file failures are counted, not returned.
//! - `ScanAndRemoveDeleted(&mut FileIndexRow, <Directory>) -> Result<u32>`:
//!   removes indexed files under `<Directory>` that no longer exist from
//!   `files`, `file_symbols`, `symbol_index` and `content_index`, returning the
//!   count; an existence-check error is treated as still existing.
//! - `ScanDirectoriesParallel(<Directories>, <Patterns>, <Config>,
//!   <MaxParallel>, <ExcludePatterns>, <MaxDepth>) -> Result<(Vec<PathBuf>,
//!   ScanDirectoryResultRow)>`: runs `ScanDirectory` per directory under a
//!   semaphore, forwarding the exclude list and depth bound, and logs each
//!   failure as an error count.
//! - `GetDirectoryStatistics(<Path>, <MaxDepth>) ->
//!   Result<DirectoryStatisticsRow>`: walks the directory with hidden entries
//!   skipped, counting files, directories, hidden entries and total bytes.
//! - `MatchesPatterns`, `MatchesPattern`, `MatchesExclude` and
//!   `GetDefaultExcludePatterns`: filename pattern helpers;
//!   `MatchesExclude(<Root>, <Path>, <Patterns>)` excludes a path when its file
//!   name or any component below `<Root>` matches (`*.ext` suffix or exact
//!   name); `GetDefaultExcludePatterns` returns `Common::Probe::Ignore::Scan`
//!   as owned strings, never a local list.
//! - Refuses a missing or non-directory path and an unreadable directory:
//!   guards return `AirError::FileSystem` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - No canonicalisation or `..` traversal check is done here; recursion is
//!   bounded by `<MaxDepth>` (default 10) and `follow_links(false)`.
//! - Include matching is against the file name only; a `*.ext` pattern tests
//!   `ends_with(ext)` with no dot boundary. Exclude patterns are matched
//!   against the file name and each directory component below the scanned root
//!   with the same rule; `GetDefaultExcludePatterns` is not consulted by
//!   `ScanDirectory` (the `ignore` walker's own ignore rules apply in
//!   addition).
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
pub use Scan::Verdict;

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
