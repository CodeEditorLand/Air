//! # LibraryAir::Indexing::Store::StoreEntry: persist the file index
//!
//! ## Contract
//!
//! - `SaveIndex(<Directory>, &FileIndex) -> Result<()>`: serialises the index
//!   to `file_index.json` through a temp file and rename.
//! - `LoadIndex(<Directory>) -> Result<FileIndex>`: parses `file_index.json`
//!   and refuses a missing version or checksum or a checksum mismatch.
//! - `LoadOrCreateIndex(<Directory>) -> Result<FileIndex>`: loads the file, or
//!   backs it up and returns a new empty index when loading fails or the file
//!   is absent.
//! - `LoadIndexWithRecovery(<Directory>, <MaxRetries>) -> Result<FileIndex>`:
//!   retries `LoadOrCreateIndex` up to `MaxRetries` times with linear backoff.
//! - `EnsureIndexDirectory`, `BackupCorruptedIndex`, `CleanupOldBackups`,
//!   `ValidateIndexFormat`, `IndexFileExists`, `GetIndexFileSize` and
//!   `GetIndexFilePath`: directory, backup and file inspection helpers.
//! - Refuses a corrupt or tampered index file: `LoadIndex` returns
//!   `AirError::Serialization` when the version or checksum is missing or the
//!   checksum does not match (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `LoadOrCreateIndex` does not return the load error: it backs up the
//!   corrupt file, logs a warning and returns an empty index, so a caller
//!   cannot tell a fresh index from a recovered one.
//! - `CleanupOldBackups` keeps `keep_count` newest backups by modification
//!   time; removal failures are logged, not returned.
//! - `ValidateIndexFormat` checks only JSON syntax, not the checksum, and
//!   `IndexFileExists` checks only existence and metadata access.

use std::path::{Path, PathBuf};

use crate::{
	AirError,
	Indexing::State::CreateState::FileIndex,
	Result,
	dev_log,
};

/// Serialise `index` to `file_index.json` via a temp file and rename.
///
/// # Errors
///
/// Returns `AirError::Serialization` when serialisation fails, or
/// `AirError::FileSystem` when the temp write or rename fails.
pub async fn SaveIndex(index_directory:&Path, index:&FileIndex) -> Result<()> {

	let index_file = index_directory.join("file_index.json");

	let temp_file = index_directory.join("file_index.json.tmp");

	let content = A!(Serialization(
		serde_json::to_string_pretty(index),

		"Failed to serialize index"
	))?;

	// Write to temp file first
	A!(FileSystem(
		tokio::fs::write(&temp_file, content).await,

		"Failed to write temp index file"
	))?;

	// Atomic rename
	A!(FileSystem(
		tokio::fs::rename(&temp_file, &index_file).await,

		"Failed to rename index file"
	))?;

	dev_log!(
		"indexing",

		"[StoreEntry] Index saved to: {} ({} files, {} symbols)",

		index_file.display(),

		index.files.len(),

		index.symbol_index.len()
	);

	Ok(())
}

/// Load and verify `file_index.json`, requiring a non-empty version and
/// checksum and a matching recomputed checksum.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the file is missing or unreadable, or
/// `AirError::Serialization` when parsing or checksum verification fails.
pub async fn LoadIndex(index_directory:&Path) -> Result<FileIndex> {

	let index_file = index_directory.join("file_index.json");

	A!(Guard(
		index_file.exists(),

		AirError::FileSystem(format!(
			"Index file does not exist: {}",

			index_file.display()
		))
	));

	let content =
		tokio::fs::read_to_string(&index_file).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read index file: {}", e))
		})?;

	let index:FileIndex = serde_json::from_str(&content).map_err(|e| {
		AirError::Serialization(format!("Failed to parse index file: {}", e))
	})?;

	// Verify index structure
	if index.index_version.is_empty() || index.index_checksum.is_empty() {
		return Err(AirError::Serialization(
			"Index missing version or checksum".to_string(),
		));
	}

	// Verify index checksum
	use crate::Indexing::State::CreateState::CalculateIndexChecksum;

	let expected_checksum = CalculateIndexChecksum(&index)?;

	if index.index_checksum != expected_checksum {
		return Err(AirError::Serialization(format!(
			"Index checksum mismatch: expected {}, got {}",

			expected_checksum, index.index_checksum
		)));
	}

	Ok(index)
}

/// Load the index when present, or back up an unreadable one and return a
/// new empty index; return a new empty index when no file exists.
///
/// # Errors
///
/// Returns an error only when `BackupCorruptedIndex` fails.
pub async fn LoadOrCreateIndex(index_directory:&Path) -> Result<FileIndex> {

	let index_file = index_directory.join("file_index.json");

	if index_file.exists() {
		// Try to load existing index
		match LoadIndex(index_directory).await {
			Ok(index) => {
				dev_log!(
					"indexing",

					"[StoreEntry] Loaded index with {} files",

					index.files.len()
				);

				Ok(index)
			},

			Err(e) => {
				dev_log!(
					"indexing",

					"warn: [StoreEntry] Failed to load index (may be \
					 corrupted): {}. Creating new index.",
					e
				);

				// Backup corrupted index
				BackupCorruptedIndex(index_directory).await?;

				Ok(CreateNewIndex())
			},
		}
	} else {
		// Create new index
		Ok(CreateNewIndex())
	}
}

/// Delegate to `CreateState::CreateNewIndex`.
fn CreateNewIndex() -> FileIndex {

	use crate::Indexing::State::CreateState::CreateNewIndex as StateCreateNewIndex;

	StateCreateNewIndex()
}

/// Create the index directory and any missing parents.
///
/// # Errors
///
/// Returns `AirError::Configuration` when `create_dir_all` fails.
pub async fn EnsureIndexDirectory(index_directory:&Path) -> Result<()> {

	tokio::fs::create_dir_all(index_directory).await.map_err(|e| {
		AirError::Configuration(format!(
			"Failed to create index directory {}: {}",

			index_directory.display(),

			e
		))
	})?;

	Ok(())
}

/// Rename `file_index.json` to `file_index.corrupted.{unix seconds}.json`
/// when it exists.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the rename fails.
pub async fn BackupCorruptedIndex(index_directory:&Path) -> Result<()> {

	let index_file = index_directory.join("file_index.json");

	let backup_file = index_directory.join(format!(
		"file_index.corrupted.{}.json",

		chrono::Utc::now().timestamp()
	));

	if !index_file.exists() {
		return Ok(());
	}

	// Rename corrupted file to backup
	tokio::fs::rename(&index_file, &backup_file).await.map_err(|e| {
		AirError::FileSystem(format!("Failed to backup corrupted index: {}", e))
	})?;

	dev_log!(
		"indexing",

		"[StoreEntry] Backed up corrupted index to: {}",

		backup_file.display()
	);

	Ok(())
}

/// Retry `LoadOrCreateIndex` up to `max_retries` times, sleeping
/// `100 * (attempt + 1)` ms between attempts.
///
/// # Errors
///
/// Returns the last load error, or `AirError::Internal` when `max_retries`
/// is 0.
pub async fn LoadIndexWithRecovery(
	index_directory:&Path,

	max_retries:usize,
) -> Result<FileIndex> {

	let mut last_error = None;

	for attempt in 0..max_retries {
		match LoadOrCreateIndex(index_directory).await {
			Ok(index) => {
				if attempt > 0 {
					dev_log!(
						"indexing",

						"[StoreEntry] Successfully loaded index after {} \
						 attempts",
						attempt + 1
					);
				}

				return Ok(index);
			},

			Err(e) => {
				last_error = Some(e);

				dev_log!(
					"indexing",

					"warn: [StoreEntry] Load attempt {} failed",

					attempt + 1
				);

				// Wait before retry
				if attempt < max_retries - 1 {
					tokio::time::sleep(tokio::time::Duration::from_millis(
						100 * (attempt + 1) as u64,
					))
					.await;
				}
			},
		}
	}

	Err(last_error.unwrap_or_else(|| {
		AirError::Internal("Failed to load index after retries".to_string())
	}))
}

/// Return `index_directory/file_index.json`.
pub fn GetIndexFilePath(index_directory:&Path) -> PathBuf {

	index_directory.join("file_index.json")
}

/// Return whether `file_index.json` exists and its metadata can be read.
///
/// # Errors
///
/// Never returns `Err`; missing files and metadata errors yield `Ok(false)`.
pub async fn IndexFileExists(index_directory:&Path) -> Result<bool> {

	let index_file = index_directory.join("file_index.json");

	if !index_file.exists() {
		return Ok(false);
	}

	// Try to read metadata to verify accessibility
	match tokio::fs::metadata(&index_file).await {
		Ok(_) => Ok(true),

		Err(_) => Ok(false),
	}
}

/// Return the size of `file_index.json` in bytes.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when metadata cannot be read.
pub async fn GetIndexFileSize(index_directory:&Path) -> Result<u64> {

	let index_file = index_directory.join("file_index.json");

	let metadata = tokio::fs::metadata(&index_file).await.map_err(|e| {
		AirError::FileSystem(format!(
			"Failed to get index file metadata: {}",

			e
		))
	})?;

	Ok(metadata.len())
}

/// Remove all but the `keep_count` newest `file_index.corrupted.*.json`
/// backups, returning the number removed.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the directory or an entry cannot be
/// read; individual removal failures are logged, not returned.
pub async fn CleanupOldBackups(
	index_directory:&Path,

	keep_count:usize,
) -> Result<usize> {

	let mut entries =
		tokio::fs::read_dir(index_directory).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read index directory: {}",

				e
			))
		})?;

	let mut backups = Vec::new();

	while let Some(entry) = entries.next_entry().await.map_err(|e| {
		AirError::FileSystem(format!("Failed to read directory entry: {}", e))
	})? {
		let file_name = A!(entry.file_name() |> Lossy);

		if file_name.starts_with("file_index.corrupted.")

			&& file_name.ends_with(".json")

		{
			match entry.metadata().await {
				Ok(metadata) => {
					match metadata.modified() {
						Ok(modified) => {
							backups.push((entry.path(), modified));
						},

						Err(_) => {},
					}
				},

				Err(_) => {},
			}
		}
	}

	// Sort by modified time (oldest first)
	backups.sort_by_key(|b| b.1);

	let mut removed_count = 0;

	// Remove old backups beyond keep_count
	for (path, _) in
		backups.iter().take(backups.len().saturating_sub(keep_count))

	{
		match tokio::fs::remove_file(path).await {
			Ok(_) => {
				dev_log!(
					"indexing",

					"[StoreEntry] Removed old backup: {}",

					path.display()
				);

				removed_count += 1;
			},

			Err(e) => {
				dev_log!(
					"indexing",

					"warn: [StoreEntry] Failed to remove backup {}: {}",

					path.display(),

					e
				);
			},
		}
	}

	Ok(removed_count)
}

/// Check that `file_index.json` parses as JSON.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the file cannot be read, or
/// `AirError::Serialization` when it is not valid JSON.
pub async fn ValidateIndexFormat(index_directory:&Path) -> Result<()> {

	let index_file = index_directory.join("file_index.json");

	let content =
		tokio::fs::read_to_string(&index_file).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read index file: {}", e))
		})?;

	// Try to parse as JSON
	let _:serde_json::Value = serde_json::from_str(&content).map_err(|e| {
		AirError::Serialization(format!("Index file is not valid JSON: {}", e))
	})?;

	Ok(())
}
