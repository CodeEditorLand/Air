/// Read the running flag, pending debounced change count and corruption
/// flag.
pub async fn Fn(context:&BackgroundIndexerContext) -> WatcherStatus {
	// With the opt-in owner (feature `ReactorIndexing`), report the owner's
	// published snapshot instead of the legacy watcher slot and debounce map.
	#[cfg(feature = "ReactorIndexing")]
	{
		if let Some(Handle) = context.reactor.lock().await.clone() {
			let Snapshot = Handle.Snapshot();

			return WatcherStatus {
				is_running:Snapshot.Watcher_Running,

				pending_count:Snapshot.Pending_Changes,

				is_corrupted:Snapshot.Is_Corrupted,
			};
		}
	}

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
	ApplicationState::ApplicationState::ApplicationStateApplicationState,
	Indexing::{
		Background::{
			Background::WatcherStatus::BackgroundWatcherStatus as WatcherStatus,
			Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
		},
		State::CreateState::Contract::FileIndex::{ContractFileIndex as FileIndexBody, FileIndexRow as FileIndex},
		Watch,
	},
	Result,
	dev_log,
};
