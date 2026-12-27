/// Signal the background tasks to stop and drop the stored watcher.
pub async fn Fn(context:&BackgroundIndexerContext) {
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
	ApplicationState::ApplicationState::Struct,
	Indexing::{
		Background::Max::{
			BackgroundIndexerContext::Struct as BackgroundIndexerContext,
			StopBackgroundTasks::Fn as StopBackgroundTasks,
			StopFileWatcher::Fn as StopFileWatcher,
		},
		State::CreateState::Contract::FileIndex::Struct as FileIndex,
		Watch,
	},
	Result,
	dev_log,
};
