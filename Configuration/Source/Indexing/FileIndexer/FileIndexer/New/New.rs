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
use crate::Indexing::FileIndexer::MaxParallelIndexing::Const as MaxParallelIndexing;
use crate::Indexing::FileIndexer::FileIndexer::Struct;

impl Struct {
	/// Expand and create the index directory, load the existing index or
	/// create a new one, verify consistency and mark the `indexing` service
	/// `Running`.
	///
	/// # Errors
	///
	/// Returns an error when path expansion or traversal validation fails, the
	/// directory cannot be created, the index cannot be backed up, consistency
	/// validation fails, or the service status update fails.
	pub async fn New(
		AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,
	) -> Result<Self> {
		let IndexingConfig = AppState.GetConfiguration().await.Indexing.clone();

		// Expand index directory path with validation
		let index_directory =
			Self::ValidateAndExpandPath(&IndexingConfig.IndexDirectory)?;

		// Create index directory if it doesn't exist with error handling
		EnsureIndexDirectory(&index_directory).await?;

		// Load or create index with corruption detection
		let file_index = LoadOrCreateIndex(&index_directory).await?;

		let indexer = Self {
			AppState:AppState.clone(),

			corruption_detected:Arc::new(AtomicBool::new(false)),

			file_index:Arc::new(RwLock::new(file_index)),

			file_watcher:Arc::new(Mutex::new(None)),

			index_directory:index_directory.clone(),

			indexing_semaphore:Arc::new(tokio::sync::Semaphore::new(
				MaxParallelIndexing,
			)),
		};

		// Verify index integrity
		indexer.VerifyIndexIntegrity().await?;

		// Initialize service status
		indexer
			.AppState
			.UpdateServiceStatus(
				"indexing",
				crate::ApplicationState::ServiceStatus::Enum::Running,
			)
			.await
			.map_err(|e| AirError::Internal(e.to_string()))?;

		dev_log!(
			"indexing",
			"[FileIndexer] Initialized with index directory: {}",
			index_directory.display()
		);

		Ok(indexer)
	}
}
