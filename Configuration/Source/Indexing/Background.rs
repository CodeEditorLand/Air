//! # LibraryAir::Indexing::Background: watcher and re-index tasks
//!
//! ## Contract
//!
//! - `BackgroundIndexerContext`: shared state for the watcher and re-index
//!   tasks: application state, file index, corruption flag, watcher slot,
//!   five-permit indexing semaphore and debounced event handler.
//! - `BackgroundIndexerContext::new(<AppState>, <FileIndex>) -> Self`: builds
//!   the context with a clear corruption flag, empty watcher slot, fresh
//!   debounce handler and five semaphore permits.
//! - `StartFileWatcher(&BackgroundIndexerContext, <Paths>) -> Result<()>`:
//!   creates a recursive watcher over the existing paths that pass
//!   `Watch::ValidateWatchPath`; events for paths passing
//!   `Watch::ShouldWatchPath` are queued in the debounced handler and skipped
//!   while the corruption flag is set.
//! - `StartDebounceProcessor(<Context>) -> JoinHandle<()>`: spawns a task that
//!   drains debounced changes every 100 ms with a 500 ms age cutoff, pausing
//!   five seconds while the corruption flag is set.
//! - `StartBackgroundTasks(<Context>) -> Result<JoinHandle<()>>`: spawns the
//!   periodic re-index task at `UpdateIntervalMinutes`.
//! - `StartAll(<Context>, <WatchPaths>) -> Result<(Option<JoinHandle<()>>,
//!   Option<JoinHandle<()>>)>`: starts the watcher and debounce processor when
//!   indexing is enabled, plus the periodic task; failures are logged and
//!   reported as `None` handles.
//! - `StopFileWatcher(&BackgroundIndexerContext)`: takes and drops the stored
//!   watcher.
//! - `StopAll(&BackgroundIndexerContext)`: logs the background-task stop and
//!   drops the watcher.
//! - `GetWatcherStatus(&BackgroundIndexerContext) -> WatcherStatus`: running
//!   flag, pending debounced count and corruption flag.
//! - Refuses background tasks when indexing is disabled: `StartBackgroundTasks`
//!   returns `AirError::Configuration` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `StopBackgroundTasks` only logs; it does not cancel the spawned tasks.
//!   Dropping a `JoinHandle` detaches a task rather than aborting it.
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

use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::Watch;
use crate::Result;
use crate::dev_log;

pub use Max::MaxWatchProcessors;
