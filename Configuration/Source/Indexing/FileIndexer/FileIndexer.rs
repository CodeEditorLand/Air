//! # Indexing::FileIndexer::FileIndexer: file indexer: walks directories into the shared index, answers file and symbol searches, reports statistics and recovers a corrupted index

#[path = "FileIndexer/New.rs"]
pub mod New;

#[path = "FileIndexer/Get.rs"]
pub mod Get;

/// File indexer: walks directories into the shared index, answers file and
/// symbol searches, reports statistics and recovers a corrupted index.
pub struct FileIndexerFileIndexer {

	/// Shared application state.
	pub AppState:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,

	/// Shared file index with metadata and symbols.
	pub file_index:Arc<RwLock<FileIndex>>,

	/// Directory where `file_index.json` is stored.
	pub index_directory:PathBuf,

	/// File watcher slot; not started by `FileIndexer`.
	pub file_watcher:Arc<Mutex<Option<notify::RecommendedWatcher>>>,

	/// Semaphore limiting parallel indexing operations.
	pub indexing_semaphore:Arc<tokio::sync::Semaphore>,

	/// Flag recording whether the index is marked corrupted. A plain flag
	/// needs no lock: it is only set and tested.
	pub corruption_detected:Arc<AtomicBool>,
}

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
