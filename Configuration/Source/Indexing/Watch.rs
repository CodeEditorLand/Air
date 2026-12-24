//! # LibraryAir::Indexing::Watch: incremental watch events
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

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use tokio::sync::RwLock;

use crate::AirError;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Result;
use crate::dev_log;

#[path = "Watch/Handle.rs"]
pub mod Handle;

#[path = "Watch/Processed.rs"]
pub mod Processed;

pub use Handle::DebouncedEventHandler::Struct as DebouncedEventHandler;

pub use Handle::FileChangeInfo;

pub use Processed::EventKindToChangeType::Fn as EventKindToChangeType;

pub use Processed::ShouldWatchPath::Fn as ShouldWatchPath;

pub use Processed::GetDefaultIgnoredPatterns::Fn as GetDefaultIgnoredPatterns;

pub use Processed::ValidateWatchPath::Fn as ValidateWatchPath;
