//! # LibraryAir::Indexing::Background::Background::StartAll: start the watcher and debounce processor when indexing is enabled, plus the periodic task; failures are logged and reported as `None` handles

/// Start the watcher and debounce processor when indexing is enabled, plus
/// the periodic task; failures are logged and reported as `None` handles.
///
/// # Errors
///
/// Never returns `Err`: watcher and background-task failures become `None`
/// handles after logging.
pub async fn Fn(
	context: Arc<BackgroundIndexerContext>,

	watch_paths: Vec<PathBuf>,
) -> Result<(Option<JoinHandle<()>>, Option<JoinHandle<()>>)> {
	// Opt-in single-owner Reactor/Proactor path (feature `ReactorIndexing` +
	// `LAND_REACTOR_INDEXING`). The owner handle owns the task lifetimes, so
	// the legacy-shaped `(None, None)` is returned; `StopAll` awaits the stop
	// reply through the stored handle.
	#[cfg(feature = "ReactorIndexing")]
	if crate::Indexing::Background::ReactorIndexer::Entry::Requested::Fn() {
		return crate::Indexing::Background::ReactorIndexer::Entry::StartAll::Fn(
			context,

			watch_paths,
		)
		.await;
	}

	let watcher_handle = if ConfigWatchEnabled(&context) {
		match StartFileWatcher(&context, watch_paths).await {
			Ok(()) => {
				// Start debounce processor
				Some(StartDebounceProcessor(context.clone()))
			},

			Err(e) => {
				dev_log!(
					"indexing",
					"error: [StartWatcher] Failed to start file watcher: {}",
					e
				);

				None
			},
		}
	} else {
		None
	};

	Ok((
		watcher_handle,
		match StartBackgroundTasks(context.clone()).await {
			Ok(handle) => Some(handle),

			Err(e) => {
				dev_log!(
					"indexing",
					"warn: [StartWatcher] Failed to start background tasks: {}",
					e
				);

				None
			},
		},
	))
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
			Background::ConfigWatchEnabled::Fn as ConfigWatchEnabled,
			Max::{
				BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
				StartBackgroundTasks::Fn as StartBackgroundTasks,
				StartDebounceProcessor::Fn as StartDebounceProcessor,
				StartFileWatcher::Fn as StartFileWatcher,
			},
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
