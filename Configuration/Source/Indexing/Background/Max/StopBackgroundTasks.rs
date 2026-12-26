/// Log that background tasks are stopping; it does not cancel the spawned
/// tasks.
pub async fn Fn(_context:&BackgroundIndexerContext) {

	// Dropping a `JoinHandle` detaches a task rather than aborting it.
	dev_log!("indexing", "[StartWatcher] Stopping background tasks");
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
		Background::Max::BackgroundIndexerContext::Struct as BackgroundIndexerContext,
		State::CreateState::Contract::FileIndex::Struct as FileIndex,
		Watch,
	},
	Result,
	dev_log,
};
