//! # Indexing::FileIndexer::FileIndexer::Get::GetIndexStatistics: count files, size, symbols and languages from the current index

impl FileIndexerFileIndexer {
	/// Count files, size, symbols and languages from the current index.
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` matches the service call surface.
	pub async fn GetIndexStatistics(
		&self,
	) -> Result<Statistics::IndexResultStatisticsRow> {
		let index = self.file_index.read().await;

		let mut language_counts: BBTreeMap<String, u32> = BBTreeMap::new();

		let total_size = index.Body.files.values().map(|m| m.Body.size).sum();

		let total_symbols =
			index.Body.files.values().map(|m| m.Body.symbol_count).sum();

		for metadata in index.Body.files.values() {
			match &metadata.Body.language {
				Some(lang) => {
					*language_counts.entry(lang.clone()).or_insert(0) += 1;
				},

				None => {},
			}
		}

		Ok(Statistics::IndexResultStatistics {
			file_count: index.Body.files.len() as u32,
			index_version: index.Body.index_version.clone(),
			language_counts,
			last_updated: index.Body.last_updated,
			total_size,
			total_symbols,
		}
		.Into_Row())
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
use bbtree::unsync::BBTreeMap;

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
