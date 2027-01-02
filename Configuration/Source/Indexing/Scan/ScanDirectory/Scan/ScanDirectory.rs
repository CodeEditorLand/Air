//! # LibraryAir::Indexing::Scan::ScanDirectory::Scan::ScanDirectory: walk a directory and return the files that pass the size, pattern and readability checks together with the scan counters

/// Walk a directory and return the files that pass the size, pattern and
/// readability checks together with the scan counters.
///
/// `patterns` is the include list (`*.ext` suffix or exact file name; empty
/// falls back to `config.FileTypes`). `exclude_patterns` removes a file whose
/// name or any directory component below `path` matches a pattern, and a
/// matching directory is not descended into. `max_depth` bounds the walk
/// depth below `path`; `0` keeps the default bound of 10.
///
/// # Errors
///
/// Returns an error when path expansion fails, the path is missing or not a
/// directory, the directory cannot be read, or the permission-check blocking
/// task fails; per-file failures are counted in the result instead.
pub async fn Fn(
	path: &str,

	patterns: Vec<String>,

	config: &IndexingConfig,

	_max_parallel: usize,

	exclude_patterns: Vec<String>,

	max_depth: u32,
) -> Result<(Vec<std::path::PathBuf>, ScanDirectoryResult)> {
	let directory_path =
		crate::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(path)?;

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

	Builder
		.max_depth(Some(if max_depth == 0 { 10 } else { max_depth as usize }))
		.hidden(false)
		.follow_links(false);

	let Walk = Builder.build_parallel();

	let MutexCandidates =
		Arc::new(Mutex::new(Vec::<std::path::PathBuf>::new()));

	let WalkSkipped = Arc::new(AtomicU32::new(0));

	let WalkErrors = Arc::new(AtomicU32::new(0));

	let Root = directory_path.clone();

	let Excludes = exclude_patterns.clone();

	Walk.run(|| {
		let Candidates = Arc::clone(&MutexCandidates);

		let Skipped = Arc::clone(&WalkSkipped);

		let Errors = Arc::clone(&WalkErrors);

		let Root = Root.clone();

		let Excludes = Excludes.clone();

		Box::new(move |Result| {
			match Result {
				Ok(entry) => {
					let Is_Directory = entry
						.file_type()
						.map(|ft| ft.is_dir())
						.unwrap_or(false);

					let Is_File = entry
						.file_type()
						.map(|ft| ft.is_file())
						.unwrap_or(false);

					// Prune an excluded directory; skip an excluded file.
					if Is_Directory {
						if MatchesExclude(&Root, entry.path(), &Excludes) {
							return ignore::WalkState::Skip;
						}
					} else if Is_File {
						let file_path = entry.path().to_path_buf();

						if MatchesExclude(&Root, entry.path(), &Excludes) {
							Skipped.fetch_add(1, Ordering::Relaxed);
						} else if entry.path_is_symlink() {
							// Check if file is a symbolic link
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

	let mut files_to_scan: Vec<std::path::PathBuf> = Vec::new();

	let mut files_found = 0u32;

	let mut files_skipped = 0u32;

	let mut errors = 0u32;

	let mut total_size = 0u64;

	files_skipped += WalkSkipped.load(Ordering::Relaxed);

	errors += WalkErrors.load(Ordering::Relaxed);

	let Candidates: Vec<std::path::PathBuf> = match MutexCandidates.lock() {
		Ok(Guard) => Guard.clone(),

		Err(Cause) => Cause.into_inner().clone(),
	};

	let Parallel = match _max_parallel {
		0 => 10,

		Count => Count,
	};

	let Limit = config.MaxFileSizeMb as u64 * 1024 * 1024;

	let Verdicts: Vec<Verdict> = futures::stream::iter(Candidates)
		.map(|file_path: std::path::PathBuf| {
			let patterns = include_patterns.clone();

			async move {
				Hosted::Execution::Spawn::Blocking(
					Hosted::Execution::Lane::ExecutionLane::Background,
					move || -> Verdict {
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
					},
				)
				.await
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
		ScanDirectoryResultBody {
			errors,
			files_found,
			files_skipped,
			total_size,
		}
		.Into_Row(),
	))
}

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
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::{
		Scan::ScanDirectory::{
			Matches::MatchesExclude::Fn as MatchesExclude,
			Scan::{
				CheckDirectoryPermissions::Fn as CheckDirectoryPermissions,
				MatchesPatterns::Fn as MatchesPatterns,
				ScanDirectoryResult::{
					ScanDirectoryResultRow as ScanDirectoryResult,
					ScanScanDirectoryResult as ScanDirectoryResultBody,
				},
			},
			Verdict::ScanVerdictEnum as Verdict,
		},
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
	},
	Result,
	dev_log,
};
