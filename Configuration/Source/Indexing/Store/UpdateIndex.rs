//! # Air::Indexing::Store::UpdateIndex: incremental index updates
//!
//! ## Contract
//!
//! - `UpdateSingleFile(&mut FileIndex, <Path>, <Config>) ->
//!   Result<Option<FileMetadata>>`: removes a missing file and returns `None`;
//!   otherwise compares the on-disk checksum with the indexed one, returns the
//!   existing metadata when unchanged, or re-scans, replaces the entry and
//!   updates index metadata.
//! - `UpdateFileContent(&mut FileIndex, <Path>, &FileMetadata) -> Result<()>`:
//!   for `text/` or JSON MIME types, replaces the file's `content_index`
//!   entries with tokens longer than two characters.
//! - `UpdateFilesBatch(&mut FileIndex, <Paths>, <Config>) ->
//!   Result<UpdateBatchResult>`: applies `UpdateSingleFile` per path, counting
//!   updates, removals and logged failures, then updates metadata.
//! - `ProcessWatcherEvent(&mut FileIndex, <Event>, <Config>) ->
//!   Result<WatcherEventResult>`: maps create, modify and remove file events to
//!   `UpdateSingleFile` or `RemoveFileFromIndex`, counting successes.
//! - `CleanupRemovedFiles(&mut FileIndex) -> Result<u32>`: removes indexed
//!   paths that no longer exist and updates metadata.
//! - `RebuildIndex(&mut FileIndex, <Directories>, <Patterns>, <Config>) ->
//!   Result<UpdateBatchResult>`: clears the index, scans the directories and
//!   re-indexes files under `MaxParallelIndexing` permits.
//! - `ValidateAndRepairIndex(&mut FileIndex) -> Result<RepairResult>`: logs a
//!   consistency error, removes empty index entries and updates metadata.
//!
//! ## Limits
//!
//! - Nothing here writes the index to disk; callers persist it separately.
//! - `ProcessWatcherEvent` ignores `UpdateSingleFile` errors and counts a
//!   `Create` or `Modify` that removed a missing file (`Ok(None)`) as updated.
//! - `RebuildIndex` logs per-file failures but reports only
//!   `scan_result.errors` in `error_count`, and waits forever on the semaphore
//!   when `MaxParallelIndexing` is 0.
//! - `ValidateAndRepairIndex` does not repair dangling references: it logs a
//!   consistency error, increments `repaired_files` once, and only drops empty
//!   map entries.
//! - `UpdateFileContent` pushes the file path once per occurrence of a token,
//!   so a token repeated in one file yields duplicate paths.
//! - A read error during `UpdateSingleFile`'s checksum comparison is treated as
//!   empty content.

use std::{path::PathBuf, sync::Arc, time::Duration};

use futures::StreamExt;

use tokio::{sync::Semaphore, time::Instant};

use crate::{
	AirError,
	Configuration::AirConfiguration::IndexingConfig,
	Indexing::State::CreateState::{FileIndex, FileMetadata},
	Result,
	dev_log,
};

/// Remove a missing file, skip an unchanged one, or re-scan and replace a
/// changed one.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata, modification time or file
/// reading fails, and propagates `IndexFileInternal` errors.
pub async fn UpdateSingleFile(
	index:&mut FileIndex,

	file_path:&PathBuf,

	config:&IndexingConfig,
) -> Result<Option<FileMetadata>> {

	let start_time = Instant::now();

	// Check if file still exists
	if !file_path.exists() {
		// File was deleted, remove from index
		crate::Indexing::State::UpdateState::RemoveFileFromIndex(
			index, file_path,
		)?;

		dev_log!(
			"indexing",

			"[UpdateIndex] Removed deleted file: {}",

			file_path.display()
		);

		return Ok(None);
	}

	// Get current file metadata
	let current_metadata = std::fs::metadata(file_path).map_err(|e| {
		AirError::FileSystem(format!("Failed to get file metadata: {}", e))
	})?;

	let current_modified = current_metadata.modified().map_err(|e| {
		AirError::FileSystem(format!("Failed to get modification time: {}", e))
	})?;

	let _current_modified_time =
		chrono::DateTime::<chrono::Utc>::from(current_modified);

	// Check if we need to update this file
	let needs_update = match index.files.get(file_path) {
		Some(old_metadata) => {
			// Update if checksums don't match (content changed)
			let checksum = crate::Indexing::Scan::ScanFile::CalculateChecksum(
				&A!(tokio::fs::read(file_path).await |> Default),
			);

			old_metadata.checksum != checksum
		},

		None => {
			// File not in index, needs to be added
			true
		},
	};

	if !needs_update {
		dev_log!("indexing", "file unchanged: {}", file_path.display());

		return Ok(index.files.get(file_path).cloned());
	}

	// Scan the file
	use crate::Indexing::{
		Scan::ScanFile::IndexFileInternal,
		State::UpdateState::UpdateIndexMetadata,
	};

	let (metadata, symbols) = IndexFileInternal(file_path, config, &[]).await?;

	// Update the index
	crate::Indexing::State::UpdateState::RemoveFileFromIndex(index, file_path)?;

	crate::Indexing::State::UpdateState::AddFileToIndex(
		index,

		file_path.clone(),

		metadata.clone(),

		symbols,
	)?;

	// Update index metadata
	UpdateIndexMetadata(index)?;

	let elapsed = start_time.elapsed();

	dev_log!(
		"indexing",

		"updated {} in {}ms ({} symbols)",

		file_path.display(),

		elapsed.as_millis(),

		metadata.symbol_count
	);

	Ok(Some(metadata))
}

/// Replace a text or JSON file's `content_index` entries with its tokens
/// longer than two characters; return early for other MIME types.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the file cannot be read as a string.
pub async fn UpdateFileContent(
	index:&mut FileIndex,

	file_path:&PathBuf,

	metadata:&FileMetadata,
) -> Result<()> {

	// Only index text files
	if !metadata.mime_type.starts_with("text/")

		&& !metadata.mime_type.contains("json")

	{
		return Ok(());
	}

	let content = tokio::fs::read_to_string(file_path).await.map_err(|e| {
		AirError::FileSystem(format!("Failed to read file content: {}", e))
	})?;

	// Remove file from existing content index entries
	for (_, files) in index.content_index.iter_mut() {
		files.retain(|p| p != file_path);
	}

	// Token-based indexing
	let tokens =
		crate::Indexing::Process::ProcessContent::TokenizeContent(&content);

	for token in tokens {
		if token.len() > 2 {
			// Only index tokens longer than 2 characters
			index
				.content_index
				.entry(token)
				.or_insert_with(Vec::new)
				.push(file_path.clone());
		}
	}

	Ok(())
}

/// Apply `UpdateSingleFile` to each path, counting updates, removals and
/// logged failures, then update index metadata.
///
/// # Errors
///
/// Propagates `UpdateIndexMetadata`, which never fails; per-file errors are
/// counted in `error_count`.
pub async fn UpdateFilesBatch(
	index:&mut FileIndex,

	file_paths:Vec<PathBuf>,

	config:&IndexingConfig,
) -> Result<UpdateBatchResult> {

	let start_time = Instant::now();

	let mut updated_count = 0u32;

	let mut removed_count = 0u32;

	let mut error_count = 0u32;

	let mut total_size = 0u64;

	for file_path in file_paths {
		match UpdateSingleFile(index, &file_path, config).await {
			Ok(Some(metadata)) => {
				updated_count += 1;

				total_size += metadata.size;
			},

			Ok(None) => {
				removed_count += 1;
			},

			Err(e) => {
				dev_log!(
					"indexing",

					"warn: [UpdateIndex] Failed to update file {}: {}",

					file_path.display(),

					e
				);

				error_count += 1;
			},
		}
	}

	// Update index metadata
	crate::Indexing::State::UpdateState::UpdateIndexMetadata(index)?;

	Ok(UpdateBatchResult {
		duration_seconds:start_time.elapsed().as_secs_f64(),
		error_count,
		removed_count,
		total_size,
		updated_count,
	})
}

/// Counters from a batch update or rebuild.
#[derive(Debug, Clone)]
pub struct UpdateBatchResult {

	/// Files updated or added.
	pub updated_count:u32,

	/// Files removed from the index.
	pub removed_count:u32,

	/// Files whose update failed.
	pub error_count:u32,

	/// Total size in bytes of updated files.
	pub total_size:u64,

	/// Time taken in seconds.
	pub duration_seconds:f64,
}

/// Apply one watcher event's paths: create and modify events call
/// `UpdateSingleFile`, remove-file events call `RemoveFileFromIndex`, and
/// other kinds are ignored.
///
/// # Errors
///
/// Propagates `UpdateIndexMetadata`, which never fails; per-path update
/// errors are ignored.
pub async fn ProcessWatcherEvent(
	index:&mut FileIndex,

	event:notify::Event,

	config:&IndexingConfig,
) -> Result<WatcherEventResult> {

	let mut updated = 0u32;

	let mut removed = 0u32;

	for file_path in event.paths {
		match event.kind {
			notify::EventKind::Create(notify::event::CreateKind::File) => {
				dev_log!(
					"indexing",

					"[UpdateIndex] File created: {}",

					file_path.display()
				);

				if UpdateSingleFile(index, &file_path, config).await.is_ok() {
					updated += 1;
				}
			},

			notify::EventKind::Modify(notify::event::ModifyKind::Data(_))

			| notify::EventKind::Modify(notify::event::ModifyKind::Name(
				notify::event::RenameMode::Both,
			)) => {
				dev_log!(
					"indexing",

					"[UpdateIndex] File modified: {}",

					file_path.display()
				);

				if UpdateSingleFile(index, &file_path, config).await.is_ok() {
					updated += 1;
				}
			},

			notify::EventKind::Remove(notify::event::RemoveKind::File) => {
				dev_log!(
					"indexing",

					"[UpdateIndex] File removed: {}",

					file_path.display()
				);

				if super::super::State::UpdateState::RemoveFileFromIndex(
					index, &file_path,
				)
				.is_ok()

				{
					removed += 1;
				}
			},

			_ => {},
		}
	}

	// Update index metadata
	super::super::State::UpdateState::UpdateIndexMetadata(index)?;

	Ok(WatcherEventResult { removed, updated })
}

/// Counters from one watcher event.
#[derive(Debug, Clone)]
pub struct WatcherEventResult {

	/// Paths whose update call returned `Ok`.
	pub updated:u32,

	/// Paths removed from the index.
	pub removed:u32,
}

/// Remove every indexed path that no longer exists and update index
/// metadata; existence-check errors are treated as still existing.
///
/// # Errors
///
/// Propagates `RemoveFileFromIndex` and `UpdateIndexMetadata`, neither of
/// which fails.
pub async fn CleanupRemovedFiles(index:&mut FileIndex) -> Result<u32> {

	let mut paths_to_remove = Vec::new();

	let all_paths:Vec<_> = index.files.keys().cloned().collect();

	// One async existence check per indexed file, bounded by the blocking
	// pool, then the removals apply in the collected order.
	let Checked:Vec<(PathBuf, bool)> = futures::stream::iter(all_paths)
		.map(|path:PathBuf| {
			async move {
				let Exists = tokio::fs::try_exists(&path).await.unwrap_or(true);

				(path, Exists)
			}
		})
		.buffer_unordered(64)
		.collect()
		.await;

	for (path, Exists) in Checked {
		if !Exists {
			paths_to_remove.push(path);
		}
	}

	for path in &paths_to_remove {
		super::super::State::UpdateState::RemoveFileFromIndex(index, path)?;
	}

	// Update index metadata
	super::super::State::UpdateState::UpdateIndexMetadata(index)?;

	dev_log!(
		"indexing",

		"[UpdateIndex] Cleaned up {} removed files",

		paths_to_remove.len()
	);

	Ok(paths_to_remove.len() as u32)
}

/// Clear the four index maps, scan the directories and re-index each file
/// under `MaxParallelIndexing` permits, then update metadata.
///
/// # Errors
///
/// Propagates scan and index-mutation errors, which the current helpers do
/// not produce; per-file indexing failures are logged only.
pub async fn RebuildIndex(
	index:&mut FileIndex,

	directories:Vec<String>,

	patterns:Vec<String>,

	config:&IndexingConfig,
) -> Result<UpdateBatchResult> {

	let start_time = Instant::now();

	// Clear current index
	index.files.clear();

	index.content_index.clear();

	index.symbol_index.clear();

	index.file_symbols.clear();

	// Scan directories
	let (files_to_index, scan_result) =
		crate::Indexing::Scan::ScanDirectory::ScanDirectoriesParallel(
			directories,

			patterns,

			config,

			10,
		)
		.await?;

	// Index all files
	let semaphore =
		Arc::new(Semaphore::new(config.MaxParallelIndexing as usize));

	let mut tasks = Vec::new();

	for file_path in files_to_index {
		let Ok(permit) = semaphore.clone().acquire_owned().await else {
			continue;
		};

		let config_clone = config.clone();

		let task = tokio::spawn(async move {
			let _permit = permit;

			crate::Indexing::Scan::ScanFile::IndexFileInternal(
				&file_path,

				&config_clone,

				&[],
			)
			.await
		});

		tasks.push(task);
	}

	let mut updated_count = 0u32;

	let mut total_size = 0u64;

	for task in tasks {
		match task.await {
			Ok(Ok((metadata, symbols))) => {
				let file_size = metadata.size;

				super::super::State::UpdateState::AddFileToIndex(
					index,

					metadata.path.clone(),

					metadata,

					symbols,
				)?;

				updated_count += 1;

				total_size += file_size;
			},

			Ok(Err(e)) => {
				dev_log!(
					"indexing",

					"warn: [UpdateIndex] Rebuild task failed: {}",

					e
				);
			},

			Err(e) => {
				dev_log!(
					"indexing",

					"warn: [UpdateIndex] Rebuild task join failed: {}",

					e
				);
			},
		}
	}

	// Update index metadata
	super::super::State::UpdateState::UpdateIndexMetadata(index)?;

	Ok(UpdateBatchResult {
		duration_seconds:start_time.elapsed().as_secs_f64(),
		error_count:scan_result.errors,
		removed_count:0,
		total_size,
		updated_count,
	})
}

/// Log a consistency error, drop empty index entries and update metadata.
///
/// # Errors
///
/// Propagates `CleanupOrphanedEntries` and `UpdateIndexMetadata`, neither
/// of which fails.
pub async fn ValidateAndRepairIndex(
	index:&mut FileIndex,
) -> Result<RepairResult> {

	let start_time = Instant::now();

	let mut repaired_files = 0u32;

	let removed_orphans;

	// Validate index consistency
	match super::super::State::UpdateState::ValidateIndexConsistency(index) {
		Ok(()) => {},

		Err(e) => {
			dev_log!(
				"indexing",

				"warn: [UpdateIndex] Index validation failed: {}",

				e
			);

			repaired_files += 1;
		},
	}

	// Clean up orphaned entries
	removed_orphans =
		super::super::State::UpdateState::CleanupOrphanedEntries(index)?;

	// Update index metadata
	super::super::State::UpdateState::UpdateIndexMetadata(index)?;

	Ok(RepairResult {
		duration_seconds:start_time.elapsed().as_secs_f64(),
		removed_orphans,
		repaired_files,
	})
}

/// Counters from a validation-and-repair pass.
#[derive(Debug, Clone)]
pub struct RepairResult {

	/// One when consistency validation reported an error, else zero.
	pub repaired_files:u32,

	/// Empty index entries removed.
	pub removed_orphans:u32,

	/// Time taken in seconds.
	pub duration_seconds:f64,
}
