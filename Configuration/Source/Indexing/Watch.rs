//! # Air::Indexing::Watch: incremental watch events
//!
//! ## Contract
//!
//! - `HandleFileEvent(<Event>, &RwLock<FileIndex>, &IndexingConfig) ->
//!   Result<()>`: on create-file and modify-data/rename-both events indexes
//!   each path, on remove-file removes it, on create-folder only logs and on
//!   remove-folder removes indexed paths starting with the folder; other kinds
//!   are logged as ignored.
//! - `DebouncedEventHandler`: coalesces changes per path; `AddChange` records
//!   the latest time, the maximum change type and a suppressed count;
//!   `ProcessPendingChanges` applies entries at least `age_cutoff` old and
//!   returns their outcomes; `ClearPending` and `PendingCount` manage the
//!   pending map.
//! - `FileChangeType::max`: `Removed` over `Modified` over `Created`.
//! - `EventKindToChangeType`, `ShouldWatchPath` and
//!   `GetDefaultIgnoredPatterns`: notify-kind mapping and ignore-pattern
//!   helpers.
//! - `ValidateWatchPath(&PathBuf) -> Result<()>`: refuses a missing path, a
//!   non-directory or an unreadable directory.
//! - Refuses a missing, non-directory or unreadable watch path:
//!   `ValidateWatchPath` returns `AirError::FileSystem` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `HandleFileEvent` and `ProcessPendingChanges` never return `Err`; per-path
//!   failures are logged and skipped, and a failed debounced change is recorded
//!   as `ProcessedChangeResult::Failed`.
//! - `ShouldWatchPath` matches each pattern as a plain substring of the lossy
//!   path, not as a glob.
//! - Symlink handling is not checked here; `ValidateWatchPath` checks only
//!   existence, directory type and read access.
//! - A folder-remove event removes indexed paths by `starts_with`, so a sibling
//!   path sharing the prefix is also removed.

use std::path::PathBuf;

use bbtree::BBTreeMap;
use tokio::sync::RwLock;

use crate::{
	AirError,
	Configuration::AirConfiguration::IndexingConfig,
	Indexing::State::CreateState::FileIndex,
	Result,
	dev_log,
};

/// Apply one filesystem event to the index: index created or modified
/// files, remove deleted files, remove indexed paths under a removed
/// folder, and log folder creation and other kinds.
///
/// # Errors
///
/// Never returns `Err`; per-path failures are logged and skipped.
pub async fn HandleFileEvent(
	event:notify::Event,

	index_arc:&RwLock<FileIndex>,

	config:&IndexingConfig,
) -> Result<()> {
	match event.kind {
		notify::EventKind::Create(notify::event::CreateKind::File) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] File created: {}",
					path.display()
				);

				let mut index = index_arc.write().await;

				match crate::Indexing::Store::UpdateIndex::UpdateSingleFile(
					&mut index, &path, config,
				)
				.await
				{
					Err(e) => {
						dev_log!(
							"indexing",
							"warn: [WatchFile] Failed to index new file {}: {}",
							path.display(),
							e
						);
					},

					Ok(_) => {},
				}
			}
		},

		notify::EventKind::Modify(notify::event::ModifyKind::Data(_))
		| notify::EventKind::Modify(notify::event::ModifyKind::Name(
			notify::event::RenameMode::Both,
		)) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] File modified: {}",
					path.display()
				);

				let mut index = index_arc.write().await;

				match crate::Indexing::Store::UpdateIndex::UpdateSingleFile(
					&mut index, &path, config,
				)
				.await
				{
					Err(e) => {
						dev_log!(
							"indexing",
							"warn: [WatchFile] Failed to re-index modified \
							 file {}: {}",
							path.display(),
							e
						);
					},

					Ok(_) => {},
				}
			}
		},

		notify::EventKind::Remove(notify::event::RemoveKind::File) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] File removed: {}",
					path.display()
				);

				let mut index = index_arc.write().await;

				match crate::Indexing::State::UpdateState::RemoveFileFromIndex(
					&mut index, &path,
				) {
					Err(e) => {
						dev_log!(
							"indexing",
							"warn: [WatchFile] Failed to remove file from \
							 index {}: {}",
							path.display(),
							e
						);
					},

					Ok(_) => {},
				}
			}
		},

		notify::EventKind::Create(notify::event::CreateKind::Folder) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] Directory created: {}",
					path.display()
				); // Directories themselves don't need indexing, just their

				// contents
			}
		},

		notify::EventKind::Remove(notify::event::RemoveKind::Folder) => {
			for path in event.paths {
				dev_log!(
					"indexing",
					"[WatchFile] Directory removed: {}",
					path.display()
				); // Remove all files from this directory

				let mut index = index_arc.write().await;

				let mut paths_to_remove = Vec::new();

				for indexed_path in index.files.keys() {
					if indexed_path.starts_with(&path) {
						paths_to_remove.push(indexed_path.clone());
					}
				}

				for indexed_path in paths_to_remove {
					let Removed = crate::Indexing::State::UpdateState::RemoveFileFromIndex(
						&mut index,

						&indexed_path,
					);

					match Removed {
						Err(e) => {
							dev_log!(
								"indexing",
								"warn: [WatchFile] Failed to remove file {}: \
								 {}",
								indexed_path.display(),
								e
							);
						},

						Ok(_) => {},
					}
				}
			}
		},

		_ => {
			// Ignore other event types
			dev_log!("indexing", "ignored event kind: {:?}", event.kind);
		},
	}

	Ok(())
}

/// Per-path change coalescer that prevents rapid successive changes from
/// causing excessive re-indexing.
pub struct DebouncedEventHandler {
	/// Pending changes keyed by path.
	pending_changes:BBTreeMap<PathBuf, FileChangeInfo>,
}

impl DebouncedEventHandler {
	/// Create an empty handler.
	pub fn new() -> Self { Self { pending_changes:BBTreeMap::new() } }

	/// Record a change for `path`: a new entry starts with suppressed count
	/// 0; an existing entry gets the new time, the maximum change type and an
	/// incremented suppressed count.
	pub async fn AddChange(&self, path:PathBuf, change_type:FileChangeType) {
		let now = std::time::Instant::now();

		let Path = path.clone();

		let _ = self.pending_changes.update_or_insert(
			path,
			FileChangeInfo {
				change_type,
				last_seen:now,
				path:Path,
				suppressed_count:0,
			},
			|_, change_info, _| {
				change_info.last_seen = now;

				change_info.change_type =
					change_type.max(change_info.change_type);

				change_info.suppressed_count += 1;
			},
		);
	}

	/// Remove and apply pending changes at least `age_cutoff` old, returning
	/// one outcome per applied change.
	///
	/// # Errors
	///
	/// Never returns `Err`; apply failures become
	/// `ProcessedChangeResult::Failed`.
	pub async fn ProcessPendingChanges(
		&self,

		age_cutoff:std::time::Duration,

		index_arc:&RwLock<FileIndex>,

		config:&IndexingConfig,
	) -> Result<Vec<ProcessedChange>> {
		let mut processed = Vec::new();

		let expired_paths = {
			let mut expired = Vec::new();

			let _ = self.pending_changes.scan::<PathBuf, ()>(
				..,
				|path, change_info| {
					if change_info.last_seen.elapsed() >= age_cutoff {
						expired.push((path.clone(), change_info.clone()));
					}

					std::ops::ControlFlow::Continue(())
				},
			);

			// Remove expired entries
			for (path, _) in &expired {
				self.pending_changes.remove(path);
			}

			expired
		};

		for (path, change_info) in expired_paths {
			dev_log!(
				"indexing",
				"[WatchFile] Processing debounced change for {} (suppressed: \
				 {})",
				path.display(),
				change_info.suppressed_count
			);

			let result = match change_info.change_type {
				FileChangeType::Created => {
					let mut index = index_arc.write().await;

					crate::Indexing::Store::UpdateIndex::UpdateSingleFile(
						&mut index, &path, config,
					)
					.await
					.map(|_| ProcessedChangeResult::Success)
					.unwrap_or(ProcessedChangeResult::Failed)
				},

				FileChangeType::Modified => {
					let mut index = index_arc.write().await;

					crate::Indexing::Store::UpdateIndex::UpdateSingleFile(
						&mut index, &path, config,
					)
					.await
					.map(|_| ProcessedChangeResult::Success)
					.unwrap_or(ProcessedChangeResult::Failed)
				},

				FileChangeType::Removed => {
					let mut index = index_arc.write().await;

					crate::Indexing::State::UpdateState::RemoveFileFromIndex(
						&mut index, &path,
					)
					.map(|_| ProcessedChangeResult::Success)
					.unwrap_or(ProcessedChangeResult::Failed)
				},
			};

			processed.push(ProcessedChange {
				change_type:change_info.change_type,
				path,
				result,
				suppressed_count:change_info.suppressed_count,
			});
		}

		Ok(processed)
	}

	/// Remove all pending changes and return how many were removed.
	pub async fn ClearPending(&self) -> usize {
		let mut count = 0usize;

		let mut keys = Vec::new();

		let _ = self.pending_changes.scan::<PathBuf, ()>(.., |path, _| {
			count += 1;

			keys.push(path.clone());

			std::ops::ControlFlow::Continue(())
		});

		for key in keys {
			self.pending_changes.remove(&key);
		}

		count
	}

	/// Return the number of pending changes.
	pub async fn PendingCount(&self) -> usize {
		let mut count = 0usize;

		let _ = self.pending_changes.scan::<PathBuf, ()>(.., |_, _| {
			count += 1;

			std::ops::ControlFlow::Continue(())
		});

		count
	}
}

impl Default for DebouncedEventHandler {
	fn default() -> Self { Self::new() }
}

/// Kind of change recorded for a path, ordered `Created < Modified <
/// Removed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FileChangeType {
	/// The path was created.
	Created,

	/// The path was modified.
	Modified,

	/// The path was removed.
	Removed,
}

impl FileChangeType {
	/// Return the higher-precedence change type: `Removed` over `Modified`
	/// over `Created`.
	pub fn max(self, other:Self) -> Self {
		// Removed takes precedence over Modified, which takes precedence over
		// Created
		match (self, other) {
			(Self::Removed, _) | (_, Self::Removed) => Self::Removed,

			(Self::Modified, _) | (_, Self::Modified) => Self::Modified,

			(Self::Created, Self::Created) => Self::Created,
		}
	}
}

/// Pending change state for one path.
#[derive(Debug, Clone)]
struct FileChangeInfo {
	/// Path the change belongs to.
	path:PathBuf,

	/// Highest-precedence change type seen since the entry was created.
	change_type:FileChangeType,

	/// Time of the most recent change event.
	last_seen:std::time::Instant,

	/// Number of later events coalesced into this entry.
	suppressed_count:usize,
}

/// Whether applying a debounced change succeeded.
#[derive(Debug, Clone)]
pub enum ProcessedChangeResult {
	/// The index update succeeded.
	Success,

	/// The index update failed.
	Failed,
}

/// One applied debounced change with its outcome.
#[derive(Debug, Clone)]
pub struct ProcessedChange {
	/// Path the change belongs to.
	pub path:PathBuf,

	/// Change type that was applied.
	pub change_type:FileChangeType,

	/// Number of later events coalesced into the entry.
	pub suppressed_count:usize,

	/// Whether the index update succeeded.
	pub result:ProcessedChangeResult,
}

/// Map a notify event kind to `Created`, `Modified` or `Removed`; other
/// kinds map to `None`.
pub fn EventKindToChangeType(kind:notify::EventKind) -> Option<FileChangeType> {
	match kind {
		notify::EventKind::Create(_) => Some(FileChangeType::Created),

		notify::EventKind::Modify(_) => Some(FileChangeType::Modified),

		notify::EventKind::Remove(_) => Some(FileChangeType::Removed),

		_ => None,
	}
}

/// Return `false` when the lossy path string contains any pattern as a
/// substring, else `true`.
pub fn ShouldWatchPath(path:&PathBuf, ignored_patterns:&[String]) -> bool {
	let path_str = path.to_string_lossy();

	// Check against ignore patterns
	for pattern in ignored_patterns {
		if path_str.contains(pattern) {
			return false;
		}
	}

	true
}

/// Return the default ignored-path substrings.
pub fn GetDefaultIgnoredPatterns() -> Vec<String> {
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
		"*.swp".to_string(),
		"*.tmp".to_string(),
	]
}

/// Verify the path exists, is a directory and can be opened for reading.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the path does not exist, is not a
/// directory, or `read_dir` fails.
pub fn ValidateWatchPath(path:&PathBuf) -> Result<()> {
	A!(Guard(
		path.exists(),
		AirError::FileSystem(format!(
			"Watch path does not exist: {}",
			path.display()
		))
	));

	A!(Guard(
		path.is_dir(),
		AirError::FileSystem(format!(
			"Watch path is not a directory: {}",
			path.display()
		))
	));

	// Check read access
	std::fs::read_dir(path).map_err(|e| {
		AirError::FileSystem(format!(
			"Cannot access watch path {}: {}",
			path.display(),
			e
		))
	})?;

	Ok(())
}
