//! # Indexing::FileIndexer: build and query the file index
//!
//! ## Contract
//!
//! - `FileIndexer::New(<AppState>) -> Result<Self>`: expands and creates the
//!   index directory, loads the existing index or creates a new one, verifies
//!   consistency and marks the `indexing` service `Running`.
//! - `IndexDirectory(&self, <Path>, <Patterns>, <ExcludePatterns>, <MaxDepth>)
//!   -> Result<IndexResultRow>`: scans the directory (honouring the exclude
//!   patterns and depth bound), indexes each file under a semaphore sized by
//!   `Indexing.MaxParallelIndexing`, records symbols, removes deleted files,
//!   updates metadata, saves the index and returns the run counters.
//! - `SearchFiles(&self, <Query>, <Path>, <Language>) ->
//!   Result<PaginatedSearchResultsRow>`: delegates to `QueryIndexSearch` under
//!   a read lock.
//! - `SearchSymbols(&self, <Query>, <MaxResults>) ->
//!   Result<Vec<SymbolInfoRow>>`: returns at most `MaxResults` symbols whose
//!   name contains the query case-insensitively (`CollectSymbols` enforces the
//!   bound on every push).
//! - `GetFileSymbols(&self, <FilePath>) -> Result<Vec<SymbolInfoRow>>`: returns
//!   the recorded symbols for a file, or an empty list when it is absent.
//! - `GetFileInfo(&self, <Path>) -> Result<Option<FileMetadataRow>>`: returns
//!   the indexed metadata for a path, or `None` when it is not indexed.
//! - `GetIndexStatistics(&self) -> Result<IndexResultStatisticsRow>`: counts
//!   files, size, symbols and languages from the current index.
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
//! - `SearchSymbols` iterates the `BBTreeMap` symbol index, so the order of
//!   returned symbols within the `max_results` bound is unspecified.
//! - `FileIndexer` never starts the file watcher it holds; `Background` owns
//!   watching and re-index tasks.

#[path = "FileIndexer/MaxParallelIndexing.rs"]
pub mod MaxParallelIndexing;

#[path = "FileIndexer/FileIndexer.rs"]
pub mod FileIndexer;

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use tokio::sync::{Mutex, RwLock};

use crate::{
	AirError,
	ApplicationState::ApplicationState::ApplicationStateApplicationState,
	Configuration::ConfigurationManager,
	Indexing::{
		IndexResult,
		IndexResult::Statistics,
		Scan::{
			ScanDirectory::{
				Matches::ScanDirectoriesParallel::Fn as ScanDirectoriesParallel,
				Scan::ScanAndRemoveDeleted::Fn as ScanAndRemoveDeleted,
			},
			ScanFile::Read::IndexFileInternal::Fn as IndexFileInternal,
		},
		State::{
			CreateState::{
				Build::CreateNewIndex::Fn as CreateNewIndex,
				Contract::{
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
			},
			UpdateState::{
				Add::UpdateIndexMetadata::Fn as UpdateIndexMetadata,
				Update::ValidateIndexConsistency::Fn as ValidateIndexConsistency,
			},
		},
		Store::{
			QueryIndex::Max::{
				PaginatedSearchResults::{
					MaxPaginatedSearchResults as PaginatedSearchResultsBody,
					PaginatedSearchResultsRow as PaginatedSearchResults,
				},
				QueryIndexSearch::Fn as QueryIndexSearch,
				SearchQuery::{
					MaxSearchQuery as SearchQueryBody,
					SearchQueryRow as SearchQuery,
				},
			},
			StoreEntry::Save::{
				BackupCorruptedIndex::Fn as BackupCorruptedIndex,
				EnsureIndexDirectory::Fn as EnsureIndexDirectory,
				LoadOrCreateIndex::Fn as LoadOrCreateIndex,
				SaveIndex::Fn as SaveIndex,
			},
			UpdateIndex::Update::UpdateFileContent::Fn as UpdateFileContent,
		},
	},
	Result,
	dev_log,
};
