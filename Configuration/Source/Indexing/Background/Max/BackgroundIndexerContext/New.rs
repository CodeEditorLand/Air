//! # LibraryAir::Indexing::Background::Max::BackgroundIndexerContext::New: create a context with a clear corruption flag, empty watcher slot, fresh debounce handler, shutdown generation zero and five semaphore permits

impl MaxBackgroundIndexerContext {
	/// Create a context with a clear corruption flag, empty watcher slot,
	/// fresh debounce handler, shutdown generation zero and five semaphore
	/// permits.
	pub fn new(
		app_state:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,

		file_index: Arc<RwLock<FileIndex>>,
	) -> Self {
		Self {
			app_state,

			corruption_detected: Arc::new(AtomicBool::new(false)),

			debounced_handler: Arc::new(Watch::DebouncedEventHandler::new()),

			file_index,

			file_watcher: Arc::new(Mutex::new(None)),

			indexing_semaphore: Arc::new(Semaphore::new(MaxWatchProcessors)),

			shutdown: Arc::new(tokio::sync::watch::channel(0u64).0),

			#[cfg(feature = "ReactorIndexing")]
			reactor: Arc::new(tokio::sync::Mutex::new(None)),
		}
	}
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
		Background::{
			Max::BackgroundIndexerContext::MaxBackgroundIndexerContext,
			MaxWatchProcessors::Const as MaxWatchProcessors,
		},
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch,
	},
	Result,
	dev_log,
};
