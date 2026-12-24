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
use crate::Indexing::Background::MaxWatchProcessors::Const as MaxWatchProcessors;
use crate::Indexing::Background::Max::BackgroundIndexerContext::Struct;

impl Struct {
	/// Create a context with a clear corruption flag, empty watcher slot,
	/// fresh debounce handler and five semaphore permits.
	pub fn new(
		app_state:Arc<crate::ApplicationState::ApplicationState::Struct>,

		file_index:Arc<RwLock<FileIndex>>,
	) -> Self {
		Self {
			app_state,

			corruption_detected:Arc::new(AtomicBool::new(false)),

			debounced_handler:Arc::new(Watch::DebouncedEventHandler::new()),

			file_index,

			file_watcher:Arc::new(Mutex::new(None)),

			indexing_semaphore:Arc::new(Semaphore::new(MaxWatchProcessors)),
		}
	}
}
