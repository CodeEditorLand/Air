#[path = "FileIndexer/New.rs"]
pub mod New;

#[path = "FileIndexer/Get.rs"]
pub mod Get;

/// File indexer: walks directories into the shared index, answers file and
/// symbol searches, reports statistics and recovers a corrupted index.
pub struct Struct {
	/// Shared application state.
	pub AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,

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
	collections::HashMap,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};
use tokio::sync::{Mutex, RwLock};
use crate::AirError;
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
