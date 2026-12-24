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
	/// Scan a directory, index its files in parallel, record symbols, remove
	/// deleted files, update metadata, save the index and return the run
	/// counters.
	///
	/// # Errors
	///
	/// Returns an error from the directory scan, path validation, deleted-file
	/// removal, metadata update or index save; per-file indexing failures are
	/// counted instead.
	pub async fn IndexDirectory(
		&self,

		path:String,

		patterns:Vec<String>,
	) -> Result<IndexResult::Struct> {
		let start_time = std::time::Instant::now();

		dev_log!(
			"indexing",
			"[FileIndexer] Starting directory index: {}",
			path
		);

		let config = self.AppState.GetConfiguration().await.Indexing.clone();

		// Scan directory
		let (files_to_index, _scan_result) = ScanDirectoriesParallel(
			vec![path.clone()],
			patterns.clone(),
			&config,
			MaxParallelIndexing,
		)
		.await?;

		// Index files in parallel
		let semaphore = self.indexing_semaphore.clone();

		let config_clone = config.clone();

		let mut index_tasks = Vec::new();

		for file_path in files_to_index {
			let Ok(permit) = semaphore.clone().acquire_owned().await else {
				continue;
			};

			let config_for_task = config_clone.clone();

			index_tasks.push(tokio::spawn(async move {
				let _permit = permit;

				IndexFileInternal(&file_path, &config_for_task, &[]).await
			}));
		}

		// Collect results
		let mut index = self.file_index.write().await;

		let mut indexed_paths = std::collections::HashSet::new();

		let mut files_indexed = 0u32;

		let mut total_size = 0u64;

		let mut symbols_extracted = 0u32;

		let mut files_with_errors = 0u32;

		for task in index_tasks {
			match task.await {
				Ok(Ok((metadata, symbols))) => {
					let file_path = metadata.path.clone();

					index.files.insert(file_path.clone(), metadata.clone());

					indexed_paths.insert(file_path.clone());

					// Index content for search
					match UpdateFileContent(&mut index, &file_path, &metadata)
						.await
					{
						Err(e) => {
							dev_log!(
								"indexing",
								"warn: [FileIndexer] Failed to index content \
								 for {}: {}",
								file_path.display(),
								e
							);
						},

						Ok(_) => {},
					}

					// Index symbols
					index
						.file_symbols
						.insert(file_path.clone(), symbols.clone());

					symbols_extracted += symbols.len() as u32;

					// Update symbol index
					for symbol in symbols {
						index
							.symbol_index
							.entry(symbol.name.clone())
							.or_insert_with(Vec::new)
							.push(SymbolLocation {
								file_path:file_path.clone(),
								line:symbol.line,
								symbol,
							});
					}

					files_indexed += 1;

					total_size += metadata.size;
				},

				Ok(Err(_)) => {
					files_with_errors += 1;
				},

				Err(e) => {
					dev_log!(
						"indexing",
						"error: [FileIndexer] Indexing task failed: {}",
						e
					);

					files_with_errors += 1;
				},
			}
		}

		// Remove files that were indexed before but no longer exist
		ScanAndRemoveDeleted(&mut index, &Self::ValidateAndExpandPath(&path)?)
			.await?;

		// Update index metadata
		UpdateIndexMetadata(&mut index)?;

		// Save index to disk
		SaveIndex(&self.index_directory, &index).await?;

		let duration = start_time.elapsed().as_secs_f64();

		dev_log!(
			"indexing",
			"[FileIndexer] Indexing completed: {} files, {} bytes, {} \
			 symbols, {} errors in {:.2}s",
			files_indexed,
			total_size,
			symbols_extracted,
			files_with_errors,
			duration
		);

		Ok(IndexResult::Struct {
			duration_seconds:duration,
			files_indexed,
			files_with_errors,
			symbols_extracted,
			total_size,
		})
	}
}
