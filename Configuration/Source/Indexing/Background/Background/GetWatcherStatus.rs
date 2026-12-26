/// Read the running flag, pending debounced change count and corruption
/// flag.
pub async fn Fn(context:&BackgroundIndexerContext) -> WatcherStatus {

	let is_running = context.file_watcher.lock().await.is_some();

	let pending_count = context.debounced_handler.PendingCount().await;

	WatcherStatus {
		is_corrupted:context.corruption_detected.load(Ordering::Acquire),

		is_running,

		pending_count,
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
	ApplicationState::ApplicationState::Struct,
	Indexing::{
		Background::{
			Background::WatcherStatus::Struct as WatcherStatus,
			Max::BackgroundIndexerContext::Struct as BackgroundIndexerContext,
		},
		State::CreateState::Contract::FileIndex::Struct as FileIndex,
		Watch,
	},
	Result,
	dev_log,
};
