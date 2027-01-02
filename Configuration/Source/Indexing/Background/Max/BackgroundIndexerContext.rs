//! # LibraryAir::Indexing::Background::Max::BackgroundIndexerContext: shared state for the watcher, debounce processor and periodic re-index tasks

#[path = "BackgroundIndexerContext/New.rs"]
pub mod New;

/// Shared state for the watcher, debounce processor and periodic re-index
/// tasks.
pub struct MaxBackgroundIndexerContext {

	/// Shared application state.
	pub app_state:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,

	/// Shared file index behind a read-write lock.
	pub file_index:Arc<RwLock<FileIndex>>,

	/// Flag that pauses watcher and debounce work while the index is
	/// marked corrupted. A plain flag needs no lock: readers only test it.
	pub corruption_detected:Arc<AtomicBool>,

	/// Active file watcher, when one is running.
	pub file_watcher:Arc<Mutex<Option<notify::RecommendedWatcher>>>,

	/// Semaphore limiting parallel watch operations.
	pub indexing_semaphore:Arc<Semaphore>,

	/// Debounced handler that coalesces file change events.
	pub debounced_handler:Arc<Watch::DebouncedEventHandler>,

	/// Shutdown generation observed by the debounce and periodic re-index
	/// tasks. Each task captures the generation it was started under and
	/// exits when it changes; `StopBackgroundTasks` increments it, so a task
	/// restarted after a stop never observes an earlier stop.
	pub shutdown:Arc<tokio::sync::watch::Sender<u64>>,

	/// Opt-in single-owner background indexing handle (feature
	/// `ReactorIndexing`), stored by `ReactorIndexer::Entry::StartAll::Fn`.
	/// `None` means the legacy watcher/debounce/periodic path owns background
	/// indexing.
	#[cfg(feature = "ReactorIndexing")]
	pub reactor: Arc<
		tokio::sync::Mutex<
			Option<crate::Indexing::Background::ReactorIndexer::Handle::Struct>,

		>,

	>,
}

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

use crate::{
	AirError,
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
