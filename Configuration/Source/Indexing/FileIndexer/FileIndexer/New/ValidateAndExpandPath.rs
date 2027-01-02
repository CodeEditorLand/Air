//! # Indexing::FileIndexer::FileIndexer::New::ValidateAndExpandPath: expand `path` and reject any result containing `..`

impl FileIndexerFileIndexer {
	/// Expand `path` and reject any result containing `..`.
	///
	/// # Errors
	///
	/// Returns an error when `ExpandPath` fails or the expanded path contains
	/// `..` (`AirError::FileSystem`).
	pub(crate) fn ValidateAndExpandPath(path: &str) -> Result<PathBuf> {
		let expanded = ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(path)?;

		// Prevent path traversal attacks
		let path_str = expanded.to_string_lossy();

		if path_str.contains("..") {
			return Err(AirError::FileSystem(
				"Path contains invalid traversal sequence".to_string(),
			));
		}

		Ok(expanded)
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
