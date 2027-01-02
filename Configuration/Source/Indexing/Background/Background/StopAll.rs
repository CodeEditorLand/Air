//! # LibraryAir::Indexing::Background::Background::StopAll: signal the background tasks to stop and drop the stored watcher

/// Signal the background tasks to stop and drop the stored watcher.
pub async fn Fn(context: &BackgroundIndexerContext) {
	// When the opt-in owner handle is stored on the context (feature
	// `ReactorIndexing`), stop through it and await the stop reply.
	#[cfg(feature = "ReactorIndexing")]
	if crate::Indexing::Background::ReactorIndexer::Entry::StopAll::Fn(context)
		.await
	{
		return;
	}

	StopBackgroundTasks(context).await;

	StopFileWatcher(context).await;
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
		Background::Max::{
			BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
			StopBackgroundTasks::Fn as StopBackgroundTasks,
			StopFileWatcher::Fn as StopFileWatcher,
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
