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
use crate::Indexing::FileIndexer::FileIndexer::Struct;

impl Struct {
	/// Count files, size, symbols and languages from the current index.
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` matches the service call surface.
	pub async fn GetIndexStatistics(&self) -> Result<Statistics::Struct> {
		let index = self.file_index.read().await;

		let mut language_counts:HashMap<String, u32> = HashMap::new();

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

		Ok(Statistics::Struct {
			file_count:index.files.len() as u32,
			index_version:index.index_version.clone(),
			language_counts,
			last_updated:index.last_updated,
			total_size,
			total_symbols,
		})
	}
}
