//! # Indexing::FileIndexer::FileIndexer::New::IndexDirectory: scan a directory, index its files in parallel, record symbols, remove deleted files, update metadata, save the index and return the run counters

impl FileIndexerFileIndexer {
	/// Scan a directory, index its files in parallel, record symbols, remove
	/// deleted files, update metadata, save the index and return the run
	/// counters. `exclude_patterns` filters files and directory subtrees by
	/// name (`*.ext` suffix or exact match) and `max_depth` bounds recursion
	/// below `path` (`0` keeps the default bound of 10).
	///
	/// # Errors
	///
	/// Returns an error from the directory scan, path validation, deleted-file
	/// removal, metadata update or index save; per-file indexing failures are
	/// counted instead.
	pub async fn IndexDirectory(
		&self,

		path: String,

		patterns: Vec<String>,

		exclude_patterns: Vec<String>,

		max_depth: u32,
	) -> Result<IndexResult::IndexResultRow> {
		let Clock = Hosted::Time::System_Clock::New();

		let start_time = Clock.Uptime();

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
			config.MaxParallelIndexing.max(1) as usize,
			exclude_patterns,
			max_depth,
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

			index_tasks.push(
				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						let _permit = permit;

						IndexFileInternal(&file_path, &config_for_task, &[])
							.await
					},
				)
				.expect("Hosted::Execution spawn requires a Tokio runtime"),
			);
		}

		// Collect results
		let mut index = self.file_index.write().await;

		let mut files_indexed = 0u32;

		let mut total_size = 0u64;

		let mut symbols_extracted = 0u32;

		let mut files_with_errors = 0u32;

		for task in index_tasks {
			match task.await {
				Ok(Ok((metadata, symbols))) => {
					let file_path = metadata.Body.path.clone();

					index
						.Body
						.files
						.insert(file_path.clone(), metadata.clone());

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
						.Body
						.file_symbols
						.insert(file_path.clone(), symbols.clone());

					symbols_extracted += symbols.len() as u32;

					// Update symbol index
					for symbol in symbols {
						index
							.Body
							.symbol_index
							.entry(symbol.Body.name.clone())
							.or_insert_with(Vec::new)
							.push(
								SymbolLocationBody {
									file_path: file_path.clone(),
									line: symbol.Body.line,
									symbol,
								}
								.Into_Row(),
							);
					}

					files_indexed += 1;

					total_size += metadata.Body.size;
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

		let duration = Clock.Uptime().saturating_sub(start_time).as_secs_f64();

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

		Ok(IndexResult::IndexingIndexResult {
			duration_seconds: duration,
			files_indexed,
			files_with_errors,
			symbols_extracted,
			total_size,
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
