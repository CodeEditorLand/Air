//! # Air::Indexing::Scan::ScanDirectory: recursive directory scan
//!
//! ## Contract
//!
//! - `ScanDirectory(<Path>, <Patterns>, <Config>, <MaxParallel>) ->
//!   Result<(Vec<PathBuf>, ScanDirectoryResult)>`: expands and checks the
//!   directory, walks it with `ignore::WalkBuilder` at depth 10 with hidden
//!   entries included and symlinks not followed, skips symlink files, then
//!   validates candidates in blocking tasks: rejects files over
//!   `MaxFileSizeMb`, names not matching `Patterns` (or `Config.FileTypes` when
//!   `Patterns` is empty) and unreadable files; per-file failures are counted,
//!   not returned.
//! - `ScanAndRemoveDeleted(&mut FileIndex, <Directory>) -> Result<u32>`:
//!   removes indexed files under `<Directory>` that no longer exist from
//!   `files`, `file_symbols`, `symbol_index` and `content_index`, returning the
//!   count; an existence-check error is treated as still existing.
//! - `ScanDirectoriesParallel(<Directories>, <Patterns>, <Config>,
//!   <MaxParallel>) -> Result<(Vec<PathBuf>, ScanDirectoryResult)>`: runs
//!   `ScanDirectory` per directory under a semaphore and logs each failure as
//!   an error count.
//! - `GetDirectoryStatistics(<Path>, <MaxDepth>) ->
//!   Result<DirectoryStatistics>`: walks the directory with hidden entries
//!   skipped, counting files, directories, hidden entries and total bytes.
//! - `MatchesPatterns`, `MatchesPattern` and `GetDefaultExcludePatterns`:
//!   filename pattern helpers.
//! - Refuses a missing or non-directory path and an unreadable directory:
//!   guards return `AirError::FileSystem` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - No canonicalisation or `..` traversal check is done here; recursion is
//!   bounded by the fixed depth 10 and `follow_links(false)`.
//! - Include matching is against the file name only; a `*.ext` pattern tests
//!   `ends_with(ext)` with no dot boundary, and `GetDefaultExcludePatterns` is
//!   not consulted by `ScanDirectory` (the `ignore` walker's own ignore rules
//!   apply).
//! - `ScanDirectoriesParallel` with `MaxParallel` 0 creates a zero-permit
//!   semaphore and waits forever on the first acquire.
//! - `ScanDirectoriesParallel` and `ScanAndRemoveDeleted` never return `Err`;
//!   per-directory failures are logged and counted.
//! - `GetDirectoryStatistics` ignores metadata errors and sets `hidden(true)`
//!   on the walker, so hidden entries are skipped and `hidden_count` normally
//!   stays 0.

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

/// Counters from one directory scan.
#[derive(Debug, Clone)]
pub struct ScanDirectoryResult {

	/// Number of files accepted for indexing.
	pub files_found:u32,

	/// Number of files skipped due to patterns or size.
	pub files_skipped:u32,

	/// Number of errors encountered.
	pub errors:u32,

	/// Total size of accepted files in bytes.
	pub total_size:u64,
}

/// What one candidate file's blocking validation decided.
enum Verdict {

	/// Readable, within size limit and matching patterns, with its size.
	Indexed(std::path::PathBuf, u64),

	/// Over the configured size limit, with its size.
	Oversized(std::path::PathBuf, u64),

	/// Present but could not be opened for reading.
	Denied(std::path::PathBuf),

	/// Did not match the include patterns.
	Skipped,

	/// Metadata failed or the blocking task failed.
	Error,
}

/// Walk a directory and return the files that pass the size, pattern and
/// readability checks together with the scan counters.
///
/// # Errors
///
/// Returns an error when path expansion fails, the path is missing or not a
/// directory, the directory cannot be read, or the permission-check blocking
/// task fails; per-file failures are counted in the result instead.
pub async fn ScanDirectory(
	path:&str,

	patterns:Vec<String>,

	config:&IndexingConfig,

	_max_parallel:usize,
) -> Result<(Vec<std::path::PathBuf>, ScanDirectoryResult)> {

	let directory_path =
		crate::Configuration::ConfigurationManager::Struct::ExpandPath(path)?;

	// Validate directory exists and is accessible
	A!(Guard(
		directory_path.exists(),

		AirError::FileSystem(format!("Directory does not exist: {}", path))
	));

	A!(Guard(
		directory_path.is_dir(),

		AirError::FileSystem(format!("Path is not a directory: {}", path))
	));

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
					let metadata = Compositional::Recover! {
						Result: std::fs::metadata(&file_path),
						Miss: return Verdict::Error,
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

		ScanDirectoryResult { errors, files_found, files_skipped, total_size },
	))
}

/// Remove indexed files under `directory_path` that no longer exist from all
/// four index maps and return the number removed; an existence-check error is
/// treated as still existing.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the service call surface.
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

/// Verify the directory can be read by opening a `read_dir` handle on a
/// blocking thread.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when `read_dir` fails, or the blocking
/// task's join error.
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

/// Return whether the file name matches any pattern, or `true` when
/// `patterns` is empty.
pub fn MatchesPatterns(file_path:&std::path::Path, patterns:&[String]) -> bool {

	if patterns.is_empty() {
		return true;
	}

	let file_name = A!(file_path.file_name() |> Default |> Lossy);

	for pattern in patterns {
		if MatchesPattern(&file_name, pattern) {
			return true;
		}
	}

	false
}

/// Match `filename` against `pattern`: a `*.ext` pattern checks
/// `ends_with(ext)`, any other pattern checks equality.
pub fn MatchesPattern(filename:&str, pattern:&str) -> bool {

	if pattern.starts_with("*.") {
		let Extension = &pattern[2..];

		filename.ends_with(Extension)
	} else {
		filename == pattern
	}
}

/// Return the default exclude-name list; `ScanDirectory` does not consult
/// it.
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

/// Run `ScanDirectory` for each directory under a semaphore, merging the
/// files and counters and logging per-directory failures as errors.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the service call surface.
pub async fn ScanDirectoriesParallel(
	directories:Vec<String>,

	patterns:Vec<String>,

	config:&IndexingConfig,

	max_parallel:usize,
) -> Result<(Vec<std::path::PathBuf>, ScanDirectoryResult)> {

	let semaphore = Arc::new(Semaphore::new(max_parallel));

	let mut all_files = Vec::new();

	let mut total_result = ScanDirectoryResult {
		errors:0,

		files_found:0,

		files_skipped:0,

		total_size:0,
	};

	let mut scan_tasks = Vec::new();

	for directory in directories {
		let Ok(permit) = semaphore.clone().acquire_owned().await else {
			continue;
		};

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

/// Walk a directory and count files, directories, hidden entries and total
/// bytes without reading file contents.
///
/// # Errors
///
/// Returns an error when path expansion fails or the path is not an existing
/// directory.
pub async fn GetDirectoryStatistics(
	path:&str,

	max_depth:Option<usize>,
) -> Result<DirectoryStatistics> {

	let directory_path =
		crate::Configuration::ConfigurationManager::Struct::ExpandPath(path)?;

	A!(Guard(
		directory_path.exists() && directory_path.is_dir(),

		AirError::FileSystem(format!("Invalid directory: {}", path))
	));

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
			let entry = Compositional::Recover! {
				Result: Result,
				Miss: return ignore::WalkState::Continue,
			};

			let file_type = A!(Let_Some(entry.file_type(), file_type, {
				return ignore::WalkState::Continue;
			}));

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
		directory_count,
		file_count,
		hidden_count,
		total_size,
	})
}

/// Counts from one directory walk.
#[derive(Debug, Clone)]
pub struct DirectoryStatistics {

	/// Number of regular files encountered.
	pub file_count:u64,

	/// Number of directories encountered.
	pub directory_count:u64,

	/// Number of entries whose path has a component starting with `.`.
	pub hidden_count:u64,

	/// Total size of regular files in bytes.
	pub total_size:u64,
}
