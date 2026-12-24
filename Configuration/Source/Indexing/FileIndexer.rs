//! # Indexing::FileIndexer: build and query the file index
//!
//! ## Contract
//!
//! - `FileIndexer::New(<AppState>) -> Result<Self>`: expands and creates the
//!   index directory, loads the existing index or creates a new one, verifies
//!   consistency and marks the `indexing` service `Running`.
//! - `IndexDirectory(&self, <Path>, <Patterns>) -> Result<IndexResult>`: scans
//!   the directory, indexes each file under a ten-permit semaphore, records
//!   symbols, removes deleted files, updates metadata, saves the index and
//!   returns the run counters.
//! - `SearchFiles(&self, <Query>, <Path>, <Language>) ->
//!   Result<PaginatedSearchResults>`: delegates to `QueryIndexSearch` under a
//!   read lock.
//! - `SearchSymbols(&self, <Query>, <MaxResults>) -> Result<Vec<SymbolInfo>>`:
//!   returns symbols whose name contains the query case-insensitively.
//! - `GetFileSymbols(&self, <FilePath>) -> Result<Vec<SymbolInfo>>`: returns
//!   the recorded symbols for a file, or an empty list when it is absent.
//! - `GetFileInfo(&self, <Path>) -> Result<Option<FileMetadata>>`: returns the
//!   indexed metadata for a path, or `None` when it is not indexed.
//! - `GetIndexStatistics(&self) -> Result<Statistics>`: counts files, size,
//!   symbols and languages from the current index.
//! - `RecoverFromCorruption(&self) -> Result<()>`: backs up the index file,
//!   replaces the in-memory index with an empty one and clears the corruption
//!   flag.
//! - Refuses a path containing `..`: `ValidateAndExpandPath` returns
//!   `AirError::FileSystem` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `New` does not fail on a corrupt index file: `LoadOrCreateIndex` backs up
//!   the file, logs a warning and returns a fresh empty index.
//! - Per-file indexing failures are counted in `files_with_errors` and logged,
//!   not returned; only scan, validation, metadata and save failures propagate
//!   as `Err`.
//! - `SearchSymbols` checks `max_results` only inside its per-symbol loop, so
//!   it can return more than `max_results` entries when several symbol names
//!   match.
//! - `FileIndexer` never starts the file watcher it holds; `Background` owns
//!   watching and re-index tasks.

#[path = "FileIndexer/MaxParallelIndexing.rs"]
pub mod MaxParallelIndexing;

#[path = "FileIndexer/FileIndexer.rs"]
pub mod FileIndexer;

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use tokio::sync::{Mutex, RwLock};

use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Configuration::ConfigurationManager;
use crate::Indexing::IndexResult;
use crate::Indexing::IndexResult::Statistics;
use crate::Indexing::Scan::ScanDirectory::Scan::ScanAndRemoveDeleted::Fn as ScanAndRemoveDeleted;
use crate::Indexing::Scan::ScanDirectory::Matches::ScanDirectoriesParallel::Fn as ScanDirectoriesParallel;
use crate::Indexing::Scan::ScanFile::Read::IndexFileInternal::Fn as IndexFileInternal;
use crate::Indexing::State::CreateState::Build::CreateNewIndex::Fn as CreateNewIndex;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::State::CreateState::Contract::FileMetadata::Struct as FileMetadata;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolLocation::Struct as SymbolLocation;
use crate::Indexing::State::UpdateState::Add::UpdateIndexMetadata::Fn as UpdateIndexMetadata;
use crate::Indexing::State::UpdateState::Update::ValidateIndexConsistency::Fn as ValidateIndexConsistency;
use crate::Indexing::Store::QueryIndex::Max::PaginatedSearchResults::Struct as PaginatedSearchResults;
use crate::Indexing::Store::QueryIndex::Max::QueryIndexSearch::Fn as QueryIndexSearch;
use crate::Indexing::Store::QueryIndex::Max::SearchQuery::Struct as SearchQuery;
use crate::Indexing::Store::StoreEntry::Save::BackupCorruptedIndex::Fn as BackupCorruptedIndex;
use crate::Indexing::Store::StoreEntry::Save::EnsureIndexDirectory::Fn as EnsureIndexDirectory;
use crate::Indexing::Store::StoreEntry::Save::LoadOrCreateIndex::Fn as LoadOrCreateIndex;
use crate::Indexing::Store::StoreEntry::Save::SaveIndex::Fn as SaveIndex;
use crate::Indexing::Store::UpdateIndex::Update::UpdateFileContent::Fn as UpdateFileContent;
use crate::Result;
use crate::dev_log;
