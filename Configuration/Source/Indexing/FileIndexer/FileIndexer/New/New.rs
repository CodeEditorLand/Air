//! # Indexing::FileIndexer::FileIndexer::New::New: expand and create the index directory, load the existing index or create a new one, verify consistency and mark the `indexing` service `Running`

impl FileIndexerFileIndexer {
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
		AppState:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,
	) -> Result<Self> {
		let IndexingConfig = AppState.GetConfiguration().await.Indexing.clone();

		// Expand index directory path with validation
		let index_directory =
			Self::ValidateAndExpandPath(&IndexingConfig.IndexDirectory)?;

		// Create index directory if it doesn't exist with error handling
		EnsureIndexDirectory(&index_directory).await?;

		// Load or create index with corruption detection
		let file_index = LoadOrCreateIndex(&index_directory).await?;

		let IndexingPermits =
			IndexingConfig.MaxParallelIndexing.max(1) as usize;

		let indexer = Self {
			AppState: AppState.clone(),

			corruption_detected: Arc::new(AtomicBool::new(false)),

			file_index: Arc::new(RwLock::new(file_index)),

			file_watcher: Arc::new(Mutex::new(None)),

			index_directory: index_directory.clone(),

			indexing_semaphore: Arc::new(tokio::sync::Semaphore::new(
				IndexingPermits,
			)),
		};

		// Verify index integrity
		indexer.VerifyIndexIntegrity().await?;

		// Initialize service status
		indexer
			.AppState
			.UpdateServiceStatus(
				"indexing",

				crate::ApplicationState::ServiceStatus::ApplicationStateServiceStatus::Running,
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
		FileIndexer::FileIndexer::FileIndexerFileIndexer,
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
