//! # ScanDirectory
//!
//! ## File: Indexing/Scan/ScanDirectory.rs
//!
//! ## Role in Air Architecture
//!
//! Provides directory scanning functionality for the File Indexer service,
//! handling recursive traversal of directories to discover files for indexing.
//!
//! ## Primary Responsibility
//!
//! Scan directories recursively to discover files matching include patterns
//! while respecting exclude patterns and filesystem limits.
//!
//! ## Secondary Responsibilities
//!
//! - Validate directory permissions before scanning
//! - Parallel file enumeration for performance
//! - Skip directories like node_modules, target, .git
//! - Collect files with metadata for batch processing
//!
//! ## Dependencies
//!
//! **External Crates:**
//! - `ignore` - .gitignore-aware directory walking
//! - `tokio` - Async runtime for I/O operations
//!
//! **Internal Modules:**
//! - `crate::Result` - Error handling type
//! - `crate::AirError` - Error types
//! - `crate::Configuration::AirConfiguration::IndexingConfig` - Indexing
//!   configuration
//!
//! ## Dependents
//!
//! - `Indexing::Mod::FileIndexer` - Main file indexer implementation
//! - `Indexing::Background::StartWatcher` - Background task scanning
//!
//! ## VSCode Pattern Reference
//!
//! Inspired by VSCode's file system scanning in
//! `src/vs/base/common/files/`
//!
//! ## Security Considerations
//!
//! - Path traversal protection through canonicalization
//! - Symbolic link following disabled by default
//! - Depth limits prevent infinite recursion
//! - Permission checking before access
//!
//! ## Performance Considerations
//!
//! - Parallel directory scanning with limited concurrency
//! - Batch collection of files for processing
//! - Lazy evaluation with ignore crate
//! - Early filtering by file patterns
//!
//! ## Error Handling Strategy
//!
//! Scan operations log warnings for individual errors and continue,
//! returning a result only if the top-level operation fails.
//!
//! ## Thread Safety
//!
//! Scan operations are designed to be called from async tasks and
//! return collectable results for parallel processing.

use FactoryMacro::T;
use std::{
	path::Path,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicU32, Ordering},
	},
};

use futures::StreamExt;
use tokio::sync::Semaphore;

use crate::{
	AirError,
	Configuration::AirConfiguration::IndexingConfig,
	Indexing::State::CreateState::FileIndex,
	Result,
	dev_log,
};

/// Scan directory result with statistics
#[derive(Debug, Clone)]
pub struct ScanDirectoryResult {
	/// Number of files discovered
	pub files_found:u32,

	/// Number of files skipped (due to patterns/size)
	pub files_skipped:u32,

	/// Number of errors encountered
	pub errors:u32,

	/// Total size of discovered files in bytes
	pub total_size:u64,
}

/// What one candidate file's blocking validation decided.
enum Verdict {
	Indexed(std::path::PathBuf, u64),

	Oversized(std::path::PathBuf, u64),

	Denied(std::path::PathBuf),

	Skipped,

	Error,
}

/// Scan a directory recursively and collect matching files
///
/// Features:
/// - Path traversal protection
/// - Symbolic link handling (disabled by default)
/// - File size validation
/// - Permission error handling
/// - Include/exclude pattern support
/// - Parallel scanning with semaphore limits
pub async fn ScanDirectory(
	path:&str,

	patterns:Vec<String>,

	config:&IndexingConfig,

	_max_parallel:usize,
) -> Result<(Vec<std::path::PathBuf>, ScanDirectoryResult)> {
	let directory_path =
		crate::Configuration::ConfigurationManager::Struct::ExpandPath(path)?;

	// Validate directory exists and is accessible
	if !directory_path.exists() {
		return Err(AirError::FileSystem(format!(
			"Directory does not exist: {}",
			path
		)));
	}

	if !directory_path.is_dir() {
		return Err(AirError::FileSystem(format!(
			"Path is not a directory: {}",
			path
		)));
	}

	// Check directory permissions
	CheckDirectoryPermissions(&directory_path).await?;

	// Build file patterns
	let include_patterns =
		if patterns.is_empty() { config.FileTypes.clone() } else { patterns };

	// Walk directory with .gitignore support on the ignore walker's own
	// worker threads; the candidate list and the two walk counters are the
	// only shared state.
	let mut Builder = ignore::WalkBuilder::new(&directory_path);

	Builder.max_depth(Some(10)).hidden(false).follow_links(false);

	let Walk = Builder.build_parallel();

	let MutexCandidates =
		Arc::new(Mutex::new(Vec::<std::path::PathBuf>::new()));

	let WalkSkipped = Arc::new(AtomicU32::new(0));

	let WalkErrors = Arc::new(AtomicU32::new(0));

	Walk.run(|| {
		let Candidates = Arc::clone(&MutexCandidates);

		let Skipped = Arc::clone(&WalkSkipped);

		let Errors = Arc::clone(&WalkErrors);

		Box::new(move |Result| {
			match Result {
				Ok(entry) => {
					// Only index regular files (not directories or symlinks)
					if entry.file_type().map(|ft| ft.is_file()).unwrap_or(false)
					{
						let file_path = entry.path().to_path_buf();

						// Check if file is a symbolic link
						if entry.path_is_symlink() {
							dev_log!(
								"indexing",
								"[ScanDirectory] Skipping symlink: {}",
								file_path.display()
							);

							Skipped.fetch_add(1, Ordering::Relaxed);
						} else {
							match Candidates.lock() {
								Ok(mut Guard) => Guard.push(file_path),

								Err(Cause) => {
									Cause.into_inner().push(file_path)
								},
							}
						}
					}
				},

				Err(e) => {
					dev_log!(
						"indexing",
						"warn: [ScanDirectory] Error walking directory: {}",
						e
					);

					Errors.fetch_add(1, Ordering::Relaxed);
				},
			}

			ignore::WalkState::Continue
		})
	});

	let mut files_to_scan:Vec<std::path::PathBuf> = Vec::new();

	let mut files_found = 0u32;

	let mut files_skipped = 0u32;

	let mut errors = 0u32;

	let mut total_size = 0u64;

	files_skipped += WalkSkipped.load(Ordering::Relaxed);

	errors += WalkErrors.load(Ordering::Relaxed);

	let Candidates:Vec<std::path::PathBuf> = match MutexCandidates.lock() {
		Ok(Guard) => Guard.clone(),

		Err(Cause) => Cause.into_inner().clone(),
	};

	let Parallel = match _max_parallel {
		0 => 10,

		Count => Count,
	};

	let Limit = config.MaxFileSizeMb as u64 * 1024 * 1024;

	let Verdicts:Vec<Verdict> = futures::stream::iter(Candidates)
		.map(|file_path:std::path::PathBuf| {
			let patterns = include_patterns.clone();

			async move {
				tokio::task::spawn_blocking(move || -> Verdict {
					let metadata = match std::fs::metadata(&file_path) {
						Ok(metadata) => metadata,

						Err(_) => return Verdict::Error,
					};

					let file_size = metadata.len();

					if file_size > Limit {
						return Verdict::Oversized(file_path, file_size);
					}

					if !MatchesPatterns(&file_path, &patterns) {
						return Verdict::Skipped;
					}

					// The access check is the metadata stat above plus one
					// open: a file that opens is readable.
					match std::fs::File::open(&file_path) {
						Ok(_) => Verdict::Indexed(file_path, file_size),

						Err(_) => Verdict::Denied(file_path),
					}
				})
				.await
				.unwrap_or(Verdict::Error)
			}
		})
		.buffered(Parallel.max(1))
		.collect()
		.await;

	for Each in Verdicts {
		match Each {
			Verdict::Indexed(Path, Size) => {
				files_to_scan.push(Path);

				files_found += 1;

				total_size += Size;
			},

			Verdict::Oversized(Path, Size) => {
				dev_log!(
					"indexing",
					"warn: [ScanDirectory] Skipping oversized file: {} ({} \
					 bytes)",
					Path.display(),
					Size
				);

				files_skipped += 1;
			},

			Verdict::Denied(Path) => {
				dev_log!(
					"indexing",
					"warn: [ScanDirectory] Cannot access file (permission \
					 denied): {}",
					Path.display()
				);

				errors += 1;
			},

			Verdict::Skipped => {
				files_skipped += 1;
			},

			Verdict::Error => {
				errors += 1;
			},
		}
	}

	dev_log!(
		"indexing",
		"[ScanDirectory] Directory scan completed: {} files, {} skipped, {} \
		 errors, {} bytes",
		files_found,
		files_skipped,
		errors,
		total_size
	);

	Ok((
		files_to_scan,
		ScanDirectoryResult { files_found, files_skipped, errors, total_size },
	))
}

/// Scan a directory and remove deleted files from index
pub async fn ScanAndRemoveDeleted(
	index:&mut FileIndex,

	directory_path:&Path,
) -> Result<u32> {
	let mut paths_to_remove = Vec::new();

	let all_paths:Vec<_> = index.files.keys().cloned().collect();

	// One async existence check per indexed file, bounded by the blocking
	// pool, then the removals apply in the collected order.
	let Checked:Vec<(std::path::PathBuf, bool)> =
		futures::stream::iter(all_paths)
			.map(|path:std::path::PathBuf| {
				async move {
					let Exists =
						tokio::fs::try_exists(&path).await.unwrap_or(true);

					(path, Exists)
				}
			})
			.buffer_unordered(64)
			.collect()
			.await;

	for (path, Exists) in Checked {
		if !Exists && path.starts_with(directory_path) {
			paths_to_remove.push(path);
		}
	}

	let removed_count = paths_to_remove.len();

	for path in paths_to_remove {
		index.files.remove(&path);

		index.file_symbols.remove(&path);

		// Remove from symbol index
		for (_, locations) in index.symbol_index.iter_mut() {
			locations.retain(|loc| loc.file_path != path);
		}

		// Remove from content index
		for (_, files) in index.content_index.iter_mut() {
			files.retain(|p| p != &path);
		}
	}

	Ok(removed_count as u32)
}

/// Check directory read permissions
async fn CheckDirectoryPermissions(path:&Path) -> Result<()> {
	tokio::task::spawn_blocking({
		let path = path.to_path_buf();

		move || {
			std::fs::read_dir(&path).map_err(|e| {
				AirError::FileSystem(format!(
					"Cannot read directory {}: {}",
					path.display(),
					e
				))
			})?;

			Ok(())
		}
	})
	.await?
}

/// Check if file path matches any of the provided patterns
pub fn MatchesPatterns(file_path:&std::path::Path, patterns:&[String]) -> bool {
	if patterns.is_empty() {
		return true;
	}

	let file_name =
		T!(file_path.file_name() |> Default).to_string_lossy().to_string();

	for pattern in patterns {
		if MatchesPattern(&file_name, pattern) {
			return true;
		}
	}

	false
}

/// Check if filename matches a single pattern
pub fn MatchesPattern(filename:&str, pattern:&str) -> bool {
	if pattern.starts_with("*.") {
		let extension = &pattern[2..];

		filename.ends_with(extension)
	} else {
		filename == pattern
	}
}

/// Get default exclude patterns for directory scanning
pub fn GetDefaultExcludePatterns() -> Vec<String> {
	vec![
		"node_modules".to_string(),
		"target".to_string(),
		".git".to_string(),
		".svn".to_string(),
		".hg".to_string(),
		".bzr".to_string(),
		"dist".to_string(),
		"build".to_string(),
		".next".to_string(),
		".nuxt".to_string(),
		"__pycache__".to_string(),
		"*.pyc".to_string(),
		".venv".to_string(),
		"venv".to_string(),
		"env".to_string(),
		".env".to_string(),
		".idea".to_string(),
		".vscode".to_string(),
		".DS_Store".to_string(),
		"Thumbs.db".to_string(),
	]
}

/// Parallel scan of multiple directories
pub async fn ScanDirectoriesParallel(
	directories:Vec<String>,

	patterns:Vec<String>,

	config:&IndexingConfig,

	max_parallel:usize,
) -> Result<(Vec<std::path::PathBuf>, ScanDirectoryResult)> {
	let semaphore = Arc::new(Semaphore::new(max_parallel));

	let mut all_files = Vec::new();

	let mut total_result = ScanDirectoryResult {
		files_found:0,

		files_skipped:0,

		errors:0,

		total_size:0,
	};

	let mut scan_tasks = Vec::new();

	for directory in directories {
		let permit = semaphore.clone().acquire_owned().await.unwrap();

		let config_clone = config.clone();

		let patterns_clone = patterns.clone();

		let task = tokio::spawn(async move {
			let _permit = permit;

			ScanDirectory(
				&directory,
				patterns_clone,
				&config_clone,
				max_parallel,
			)
			.await
		});

		scan_tasks.push(task);
	}

	// Collect results
	for task in scan_tasks {
		match task.await {
			Ok(Ok((files, result))) => {
				all_files.extend(files);

				total_result.files_found += result.files_found;

				total_result.files_skipped += result.files_skipped;

				total_result.errors += result.errors;

				total_result.total_size += result.total_size;
			},

			Ok(Err(e)) => {
				dev_log!(
					"indexing",
					"error: [ScanDirectory] Parallel scan failed: {}",
					e
				);

				total_result.errors += 1;
			},

			Err(e) => {
				dev_log!(
					"indexing",
					"error: [ScanDirectory] Parallel task panicked: {}",
					e
				);

				total_result.errors += 1;
			},
		}
	}

	Ok((all_files, total_result))
}

/// Get file count statistics for a directory without full scan
pub async fn GetDirectoryStatistics(
	path:&str,

	max_depth:Option<usize>,
) -> Result<DirectoryStatistics> {
	let directory_path =
		crate::Configuration::ConfigurationManager::Struct::ExpandPath(path)?;

	if !directory_path.exists() || !directory_path.is_dir() {
		return Err(AirError::FileSystem(format!(
			"Invalid directory: {}",
			path
		)));
	}

	// The walker fans entries out across its own worker threads; each count is
	// one relaxed atomic increment and the totals are read after the walk.
	let FileCount = Arc::new(std::sync::atomic::AtomicU64::new(0));

	let TotalSize = Arc::new(std::sync::atomic::AtomicU64::new(0));

	let DirectoryCount = Arc::new(std::sync::atomic::AtomicU64::new(0));

	let HiddenCount = Arc::new(std::sync::atomic::AtomicU64::new(0));

	let mut Builder = ignore::WalkBuilder::new(&directory_path);

	Builder.max_depth(max_depth).hidden(true).follow_links(false);

	let Walk = Builder.build_parallel();

	Walk.run(|| {
		let FileCount = Arc::clone(&FileCount);

		let TotalSize = Arc::clone(&TotalSize);

		let DirectoryCount = Arc::clone(&DirectoryCount);

		let HiddenCount = Arc::clone(&HiddenCount);

		Box::new(move |Result| {
			let entry = match Result {
				Ok(entry) => entry,

				Err(_) => return ignore::WalkState::Continue,
			};

			let file_type = match entry.file_type() {
				Some(file_type) => file_type,

				None => panic!("Failed to get file type"),
			};

			if file_type.is_file() {
				FileCount.fetch_add(1, std::sync::atomic::Ordering::Relaxed);

				match entry.metadata() {
					Ok(metadata) => {
						TotalSize.fetch_add(
							metadata.len(),
							std::sync::atomic::Ordering::Relaxed,
						);
					},

					Err(_) => {},
				}
			} else if file_type.is_dir() {
				DirectoryCount
					.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
			}

			if entry.depth() > 0
				&& entry
					.path()
					.components()
					.any(|c| c.as_os_str().to_string_lossy().starts_with('.'))
			{
				HiddenCount.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
			}

			ignore::WalkState::Continue
		})
	});

	let file_count = FileCount.load(std::sync::atomic::Ordering::Relaxed);

	let total_size = TotalSize.load(std::sync::atomic::Ordering::Relaxed);

	let directory_count =
		DirectoryCount.load(std::sync::atomic::Ordering::Relaxed);

	let hidden_count = HiddenCount.load(std::sync::atomic::Ordering::Relaxed);

	Ok(DirectoryStatistics {
		file_count,
		directory_count,
		hidden_count,
		total_size,
	})
}

/// Directory statistics
#[derive(Debug, Clone)]
pub struct DirectoryStatistics {
	pub file_count:u64,

	pub directory_count:u64,

	pub hidden_count:u64,

	pub total_size:u64,
}
