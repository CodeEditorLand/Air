impl FileIndexerFileIndexer {
	/// Count files, size, symbols and languages from the current index.
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` matches the service call surface.
	pub async fn GetIndexStatistics(&self) -> Result<Statistics::IndexResultStatistics> {
		let index = self.file_index.read().await;

		let mut language_counts:BBTreeMap<String, u32> = BBTreeMap::new();

		let total_size = index.files.values().map(|m| m.size).sum();

		let total_symbols = index.files.values().map(|m| m.symbol_count).sum();

		for metadata in index.files.values() {
			match &metadata.language {
				Some(lang) => {
					*language_counts.entry(lang.clone()).or_insert(0) += 1;
				},

				None => {},
			}
		}

		Ok(Statistics::IndexResultStatistics {
			file_count:index.files.len() as u32,
			index_version:index.index_version.clone(),
			language_counts,
			last_updated:index.last_updated,
			total_size,
			total_symbols,
		})
	}
}

use std::{path::PathBuf, sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	}};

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
					FileIndex::ContractFileIndex as FileIndex,
					FileMetadata::ContractFileMetadata as FileMetadata,
					SymbolInfo::ContractSymbolInfo as SymbolInfo,
					SymbolLocation::ContractSymbolLocation as SymbolLocation,
				},
			},
			UpdateState::{
				Add::UpdateIndexMetadata::Fn as UpdateIndexMetadata,
				Update::ValidateIndexConsistency::Fn as ValidateIndexConsistency,
			},
		},
		Store::{
			QueryIndex::Max::{
				PaginatedSearchResults::MaxPaginatedSearchResults as PaginatedSearchResults,
				QueryIndexSearch::Fn as QueryIndexSearch,
				SearchQuery::MaxSearchQuery as SearchQuery,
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

use bbtree::unsync::BBTreeMap;
