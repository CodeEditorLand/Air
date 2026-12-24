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
use crate::Indexing::Background::Background::ConfigWatchEnabled::Fn as ConfigWatchEnabled;
use crate::Indexing::Background::Max::StartBackgroundTasks::Fn as StartBackgroundTasks;
use crate::Indexing::Background::Max::StartDebounceProcessor::Fn as StartDebounceProcessor;
use crate::Indexing::Background::Max::StartFileWatcher::Fn as StartFileWatcher;

/// Start the watcher and debounce processor when indexing is enabled, plus
/// the periodic task; failures are logged and reported as `None` handles.
///
/// # Errors
///
/// Never returns `Err`: watcher and background-task failures become `None`
/// handles after logging.
pub async fn Fn(
	context:Arc<BackgroundIndexerContext>,

	watch_paths:Vec<PathBuf>,
) -> Result<(Option<JoinHandle<()>>, Option<JoinHandle<()>>)> {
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
