//! # LibraryAir::Indexing::Background: watcher and re-index tasks
//!
//! ## Contract
//!
//! - `BackgroundIndexerContext`: shared state for the watcher and re-index
//!   tasks: application state, file index, corruption flag, watcher slot,
//!   five-permit indexing semaphore and debounced event handler.
//! - `BackgroundIndexerContext::new(<AppState>, <FileIndexRow>) -> Self`:
//!   builds the context with a clear corruption flag, empty watcher slot, fresh
//!   debounce handler and five semaphore permits.
//! - `StartFileWatcher(&BackgroundIndexerContext, <Paths>) -> Result<()>`:
//!   creates a recursive watcher over the existing paths that pass
//!   `Watch::ValidateWatchPath`; events for paths passing
//!   `Watch::ShouldWatchPath` are queued in the debounced handler and skipped
//!   while the corruption flag is set.
//! - `StartDebounceProcessor(<Context>) -> JoinHandle<()>`: spawns a task that
//!   drains debounced changes every 100 ms with a 500 ms age cutoff, pausing
//!   five seconds while the corruption flag is set; the task exits when the
//!   context's shutdown generation changes.
//! - `StartBackgroundTasks(<Context>) -> Result<JoinHandle<()>>`: spawns the
//!   periodic re-index task at `UpdateIntervalMinutes`; the task exits when the
//!   context's shutdown generation changes.
//! - `StartAll(<Context>, <WatchPaths>) -> Result<(Option<JoinHandle<()>>,
//!   Option<JoinHandle<()>>)>`: starts the watcher and debounce processor when
//!   indexing is enabled, plus the periodic task; failures are logged and
//!   reported as `None` handles.
//! - `StopFileWatcher(&BackgroundIndexerContext)`: takes and drops the stored
//!   watcher.
//! - `StopBackgroundTasks(&BackgroundIndexerContext)`: increments the shutdown
//!   generation so the debounce processor and periodic re-index task exit.
//! - `StopAll(&BackgroundIndexerContext)`: signals the background tasks to stop
//!   and drops the watcher.
//! - `GetWatcherStatus(&BackgroundIndexerContext) -> WatcherStatusRow`: running
//!   flag, pending debounced count and corruption flag.
//! - Refuses background tasks when indexing is disabled: `StartBackgroundTasks`
//!   returns `AirError::Configuration` (mechanism: `Result`).
//! - `ReactorIndexer` (Cargo feature `ReactorIndexing`, runtime switch
//!   `LAND_REACTOR_INDEXING`): single-owner Reactor/Proactor that owns the run
//!   generation, watcher, debounce/periodic timers, pending change map and
//!   `Operations` jobs with generational `RequestKey`s; desktop `-reactor`
//!   profiles select the feature through `AirFeatures` and Mountain's sidecar
//!   spawn publishes the runtime gate when built with `ReactorBackend`.
 //!   `StartAll`, `StopAll` and `GetWatcherStatus` route to
 //!   `ReactorIndexer::Entry::StartAll::Fn`,
 //!   `ReactorIndexer::Entry::StopAll::Fn` and
 //!   `ReactorIndexer::Handle::Struct` when enabled, and the legacy path above
 //!   is unchanged otherwise.
//!
//! ## Limits
//!
//! - `StopBackgroundTasks` signals cancellation through a generation watch
//!   channel; it does not await task completion. The `JoinHandle`s returned by
//!   `StartAll`/`StartDebounceProcessor`/`StartBackgroundTasks` remain the
//!   caller's to await. Dropping a `JoinHandle` detaches a task rather than
//!   aborting it.
//! - `StartFileWatcher` silently skips paths that do not exist and logs and
//!   skips paths `ValidateWatchPath` rejects; only watcher creation and watch
//!   registration failures are returned as errors.
//! - `StartAll` logs watcher and background-task failures and still returns
//!   `Ok` with `None` handles.
//! - `ConfigWatchEnabled` reads `Indexing.Enabled`; there is no separate
//!   watcher toggle.
//! - The corruption flag is never set to `true` anywhere in Air, so the
//!   corruption-skip paths are dormant.

#[path = "Background/Max.rs"]
pub mod Max;

#[path = "Background/Background.rs"]
pub mod Background;

/// Opt-in single-owner Reactor/Proactor for background indexing (feature
/// `ReactorIndexing`). Not compiled by default.
#[cfg(feature = "ReactorIndexing")]
#[path = "Background/ReactorIndexer.rs"]
pub mod ReactorIndexer;

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use tokio::{
	sync::{Mutex, RwLock, Semaphore},
	task::JoinHandle,
};
pub use Max::MaxWatchProcessors;

use crate::{
	AirError,
	ApplicationState::ApplicationState::ApplicationStateApplicationState,
	Indexing::{
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch,
	},
	Result,
	dev_log,
};
