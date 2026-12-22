//! # Indexing::FileIndexer: build and query the file index
//!
//! ## Contract
//!
//! - `FileIndexer::New(<AppState>) -> Result<Self>`: expands and creates the
//!   index directory, loads the existing index or creates a new one, verifies
//!   consistency and marks the `indexing` service `Running`.
//! - `IndexDirectory(&self, <Path>, <Patterns>) -> Result<IndexResult>`: scans
//!   the directory, indexes each file under a ten-permit semaphore, records
//!   symbols, removes deleted files, updates metadata, saves the index and
//!   returns the run counters.
//! - `SearchFiles(&self, <Query>, <Path>, <Language>) ->
//!   Result<PaginatedSearchResults>`: delegates to `QueryIndexSearch` under a
//!   read lock.
//! - `SearchSymbols(&self, <Query>, <MaxResults>) -> Result<Vec<SymbolInfo>>`:
//!   returns symbols whose name contains the query case-insensitively.
//! - `GetFileSymbols(&self, <FilePath>) -> Result<Vec<SymbolInfo>>`: returns
//!   the recorded symbols for a file, or an empty list when it is absent.
//! - `GetFileInfo(&self, <Path>) -> Result<Option<FileMetadata>>`: returns the
//!   indexed metadata for a path, or `None` when it is not indexed.
//! - `GetIndexStatistics(&self) -> Result<Statistics>`: counts files, size,
//!   symbols and languages from the current index.
//! - `RecoverFromCorruption(&self) -> Result<()>`: backs up the index file,
//!   replaces the in-memory index with an empty one and clears the corruption
//!   flag.
//! - Refuses a path containing `..`: `ValidateAndExpandPath` returns
//!   `AirError::FileSystem` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `New` does not fail on a corrupt index file: `LoadOrCreateIndex` backs up
//!   the file, logs a warning and returns a fresh empty index.
//! - Per-file indexing failures are counted in `files_with_errors` and logged,
//!   not returned; only scan, validation, metadata and save failures propagate
//!   as `Err`.
//! - `SearchSymbols` checks `max_results` only inside its per-symbol loop, so
//!   it can return more than `max_results` entries when several symbol names
//!   match.
//! - `FileIndexer` never starts the file watcher it holds; `Background` owns
//!   watching and re-index tasks.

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
	ApplicationState::ApplicationState::Struct,
	Configuration::ConfigurationManager,
	Indexing::{
		IndexResult::{self, Statistics},
		Scan::{
			ScanDirectory::{ScanAndRemoveDeleted, ScanDirectoriesParallel},
			ScanFile::IndexFileInternal,
		},
		State::{
			CreateState::{
				CreateNewIndex,
				FileIndex,
				FileMetadata,
				SymbolInfo,
				SymbolLocation,
			},
			UpdateState::{UpdateIndexMetadata, ValidateIndexConsistency},
		},
		Store::{
			QueryIndex::{
				PaginatedSearchResults,
				QueryIndexSearch,
				SearchQuery,
			},
			StoreEntry::{
				BackupCorruptedIndex,
				EnsureIndexDirectory,
				LoadOrCreateIndex,
				SaveIndex,
			},
			UpdateIndex::UpdateFileContent,
		},
	},
	Result,
	dev_log,
};

/// Maximum number of parallel indexing operations
const MaxParallelIndexing:usize = 10;

/// File indexer: walks directories into the shared index, answers file and
/// symbol searches, reports statistics and recovers a corrupted index.
pub struct FileIndexer {

	/// Shared application state.
	pub AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,

	/// Shared file index with metadata and symbols.
	pub file_index:Arc<RwLock<FileIndex>>,

	/// Directory where `file_index.json` is stored.
	pub index_directory:PathBuf,

	/// File watcher slot; not started by `FileIndexer`.
	pub file_watcher:Arc<Mutex<Option<notify::RecommendedWatcher>>>,

	/// Semaphore limiting parallel indexing operations.
	pub indexing_semaphore:Arc<tokio::sync::Semaphore>,

	/// Flag recording whether the index is marked corrupted. A plain flag
	/// needs no lock: it is only set and tested.
	pub corruption_detected:Arc<AtomicBool>,
}

impl FileIndexer {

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
		let index_directory = Self::ValidateAndExpandPath(
			&IndexingConfig.IndexDirectory,
		)?;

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

	/// Expand `path` and reject any result containing `..`.
	///
	/// # Errors
	///
	/// Returns an error when `ExpandPath` fails or the expanded path contains
	/// `..` (`AirError::FileSystem`).
	fn ValidateAndExpandPath(path:&str) -> Result<PathBuf> {
		let expanded = ConfigurationManager::Struct::ExpandPath(path)?;

		// Prevent path traversal attacks
		let path_str = expanded.to_string_lossy();

		if path_str.contains("..") {
			return Err(AirError::FileSystem(
				"Path contains invalid traversal sequence".to_string(),
			));
		}

		Ok(expanded)
	}

	/// Validate index consistency and log the count of indexed files that no
	/// longer exist on disk.
	///
	/// # Errors
	///
	/// Returns the error from `ValidateIndexConsistency`.
	async fn VerifyIndexIntegrity(&self) -> Result<()> {
		let index = self.file_index.read().await;

		// Check consistency
		ValidateIndexConsistency(&index)?;

		// Verify all indexed files exist
		let mut missing_files = 0;

		for file_path in index.files.keys() {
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

	/// Search the index by delegating to `QueryIndexSearch` under a read
	/// lock.
	///
	/// # Errors
	///
	/// Returns the error from `QueryIndexSearch`.
	pub async fn SearchFiles(
		&self,

		query:SearchQuery,

		path:Option<String>,

		language:Option<String>,
	) -> Result<PaginatedSearchResults> {
		let index = self.file_index.read().await;

		QueryIndexSearch(&index, query, path, language).await
	}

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

	/// Return the recorded symbols for one file, or an empty list when the
	/// file is absent, for the outline view.
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` matches the service call surface.
	pub async fn GetFileSymbols(
		&self,

		file_path:&PathBuf,
	) -> Result<Vec<SymbolInfo>> {
		let index = self.file_index.read().await;

		Ok(A!(index.file_symbols.get(file_path).cloned() |> Default))
	}

	/// Return the indexed metadata for `path`, or `None` when the path is not
	/// indexed.
	///
	/// # Errors
	///
	/// Returns an error when `ValidateAndExpandPath` rejects `path`.
	pub async fn GetFileInfo(
		&self,

		path:String,
	) -> Result<Option<FileMetadata>> {
		let file_path = Self::ValidateAndExpandPath(&path)?;

		let index = self.file_index.read().await;

		Ok(index.files.get(&file_path).cloned())
	}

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

	/// Back up the index file, replace the in-memory index with an empty one
	/// and clear the corruption flag.
	///
	/// # Errors
	///
	/// Returns an error when `BackupCorruptedIndex` fails.
	pub async fn RecoverFromCorruption(&self) -> Result<()> {
		dev_log!(
			"indexing",

			"[FileIndexer] Recovering from corrupted index..."
		);

		// Backup corrupted index
		BackupCorruptedIndex(&self.index_directory).await?;

		// Create new index
		let new_index = CreateNewIndex();

		*self.file_index.write().await = new_index;

		// Clear corruption flag
		self.corruption_detected.store(false, Ordering::Release);

		dev_log!("indexing", "[FileIndexer] Index recovery completed");

		Ok(())
	}
}

impl Clone for FileIndexer {

	fn clone(&self) -> Self {
		Self {
			AppState:self.AppState.clone(),

			corruption_detected:self.corruption_detected.clone(),

			file_index:self.file_index.clone(),

			file_watcher:self.file_watcher.clone(),

			index_directory:self.index_directory.clone(),

			indexing_semaphore:self.indexing_semaphore.clone(),
		}
	}
}
