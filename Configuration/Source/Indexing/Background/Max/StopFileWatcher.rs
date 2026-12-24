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

/// Take and drop the stored file watcher, if one is running.
pub async fn Fn(context:&BackgroundIndexerContext) {
	match context.file_watcher.lock().await.take() {
		Some(watcher) => {
			drop(watcher);

			dev_log!("indexing", "[StartWatcher] File watcher stopped");
		},

		None => {},
	}
}
