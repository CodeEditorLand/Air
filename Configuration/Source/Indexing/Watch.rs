//! # LibraryAir::Indexing::Watch: incremental watch events
//!
//! ## Contract
//!
//! - `HandleFileEvent(<Event>, &RwLock<FileIndexRow>, &IndexingConfig) ->
//!   Result<()>`: on create-file and modify-data/rename-both events indexes
//!   each path, on remove-file removes it, on create-folder only logs and on
//!   remove-folder removes indexed paths starting with the folder; other kinds
//!   are logged as ignored.
//! - `DebouncedEventHandler`: coalesces changes per path over the shared
//!   `Hosted::Debounce::Coalescer`; `AddChange` merges the maximum change type,
//!   refreshes the sliding deadline and counts suppressed events;
//!   `ProcessPendingChanges` ticks the coalescer and applies entries whose
//!   deadline has passed (500 ms after their latest change) and returns their
//!   outcomes; `ClearPending` flushes and `PendingCount` reads the bounded
//!   pending map.
//! - `FileChangeType::max`: `Removed` over `Modified` over `Created`.
//! - `EventKindToChangeType`, `ShouldWatchPath` and
//!   `GetDefaultIgnoredPatterns`: notify-kind mapping and ignore-pattern
//!   helpers; `GetDefaultIgnoredPatterns` returns
//!   `Common::Probe::Ignore::Watch` as owned strings, never a local list.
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

#[path = "Watch/Handle.rs"]
pub mod Handle;

#[path = "Watch/Processed.rs"]
pub mod Processed;

use std::path::PathBuf;

use tokio::sync::RwLock;
pub use Handle::{
	DebouncedEventHandler::HandleDebouncedEventHandler as DebouncedEventHandler,
	FileChangeInfo,
};
pub use Processed::{
	EventKindToChangeType::Fn as EventKindToChangeType,
	GetDefaultIgnoredPatterns::Fn as GetDefaultIgnoredPatterns,
	ShouldWatchPath::Fn as ShouldWatchPath,
	ValidateWatchPath::Fn as ValidateWatchPath,
};

use crate::{
	AirError,
	Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
	Indexing::State::CreateState::Contract::FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	Result,
	dev_log,
};
