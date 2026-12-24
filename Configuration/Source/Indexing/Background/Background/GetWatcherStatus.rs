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
use crate::Indexing::Background::Max::BackgroundIndexerContext::Struct as BackgroundIndexerContext;
use crate::Indexing::Background::Background::WatcherStatus::Struct as WatcherStatus;

/// Read the running flag, pending debounced change count and corruption
/// flag.
pub async fn Fn(
	context:&BackgroundIndexerContext,
) -> WatcherStatus {
	let is_running = context.file_watcher.lock().await.is_some();

	let pending_count = context.debounced_handler.PendingCount().await;

	WatcherStatus {
		is_corrupted:context.corruption_detected.load(Ordering::Acquire),

		is_running,

		pending_count,
	}
}
