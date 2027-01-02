//! # LibraryAir::Indexing::Background::Max::StopFileWatcher: take and drop the stored file watcher, if one is running

/// Take and drop the stored file watcher, if one is running.
pub async fn Fn(context: &BackgroundIndexerContext) {
	match context.file_watcher.lock().await.take() {
		Some(watcher) => {
			drop(watcher);

			dev_log!("indexing", "[StartWatcher] File watcher stopped");
		},

		None => {},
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
		Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch,
	},
	Result,
	dev_log,
};
