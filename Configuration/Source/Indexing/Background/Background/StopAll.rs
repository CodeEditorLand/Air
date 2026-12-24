/// Log the background-task stop and drop the stored watcher.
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
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::Indexing::State::CreateState::Contract::FileIndex::Struct as FileIndex;
use crate::Indexing::Watch;
use crate::Result;
use crate::dev_log;
use crate::Indexing::Background::Max::BackgroundIndexerContext::Struct as BackgroundIndexerContext;
use crate::Indexing::Background::Max::StopBackgroundTasks::Fn as StopBackgroundTasks;
use crate::Indexing::Background::Max::StopFileWatcher::Fn as StopFileWatcher;
