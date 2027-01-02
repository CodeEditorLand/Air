//! # LibraryAir::Indexing::Background::Max::StopBackgroundTasks: signal the debounce processor and periodic re-index task to stop by incrementing the context's shutdown generation

/// Signal the debounce processor and periodic re-index task to stop by
/// incrementing the context's shutdown generation.
pub async fn Fn(context: &BackgroundIndexerContext) {
	let Next = context.shutdown.borrow().wrapping_add(1);

	context.shutdown.send_replace(Next);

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
