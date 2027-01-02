//! # Indexing::FileIndexer::FileIndexer::New::VerifyIndexIntegrity: validate index consistency and log the count of indexed files that no longer exist on disk

impl FileIndexerFileIndexer {
	/// Validate index consistency and log the count of indexed files that no
	/// longer exist on disk.
	///
	/// # Errors
	///
	/// Returns the error from `ValidateIndexConsistency`.
	pub(crate) async fn VerifyIndexIntegrity(&self) -> Result<()> {
		let index = self.file_index.read().await;

		// Check consistency
		ValidateIndexConsistency(&index)?;

		// Verify all indexed files exist
		let mut missing_files = 0;

		for file_path in index.Body.files.keys() {
			if !file_path.exists() {
				missing_files += 1;
			}
		}

		if missing_files > 0 {
			dev_log!(
				"indexing",
				"warn: [FileIndexer] Found {} missing files in index",
				missing_files
			);
		}

		dev_log!(
			"indexing",
			"[FileIndexer] Index integrity verified successfully"
		);

		Ok(())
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
