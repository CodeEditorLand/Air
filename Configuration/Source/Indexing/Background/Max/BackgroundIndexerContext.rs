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

pub mod New;

/// Shared state for the watcher, debounce processor and periodic re-index
/// tasks.
pub struct Struct {
	/// Shared application state.
	pub app_state:Arc<crate::ApplicationState::ApplicationState::Struct>,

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
}
