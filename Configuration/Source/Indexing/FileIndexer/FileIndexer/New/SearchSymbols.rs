impl Struct {

	/// Return symbols whose name contains `query` case-insensitively, for
	/// go-to-symbol.
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` matches the service call surface.
	pub async fn SearchSymbols(
		&self,

		query:&str,

		max_results:u32,
	) -> Result<Vec<SymbolInfo>> {
		let index = self.file_index.read().await;

		let query_lower = query.to_lowercase();

		let mut results = Vec::new();

		for (symbol_name, locations) in &index.symbol_index {
			if symbol_name.to_lowercase().contains(&query_lower) {
				for loc in locations.iter().take(max_results as usize) {
					results.push(loc.symbol.clone());

					if results.len() >= max_results as usize {
						break;
					}
				}
			}
		}

		Ok(results)
	}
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

use crate::{
	AirError,
	Configuration::ConfigurationManager,
	Indexing::{
		FileIndexer::FileIndexer::Struct,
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
					FileIndex::Struct as FileIndex,
					FileMetadata::Struct as FileMetadata,
					SymbolInfo::Struct as SymbolInfo,
					SymbolLocation::Struct as SymbolLocation,
				},
			},
			UpdateState::{
				Add::UpdateIndexMetadata::Fn as UpdateIndexMetadata,
				Update::ValidateIndexConsistency::Fn as ValidateIndexConsistency,
			},
		},
		Store::{
			QueryIndex::Max::{
				PaginatedSearchResults::Struct as PaginatedSearchResults,
				QueryIndexSearch::Fn as QueryIndexSearch,
				SearchQuery::Struct as SearchQuery,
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
