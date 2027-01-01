/// Snapshot of the watcher's running, pending and corruption state.
#[derive(Debug, Clone)]
pub struct BackgroundWatcherStatus {
	/// Whether a watcher is stored on the context.
	pub is_running:bool,

	/// Number of debounced changes waiting to be processed.
	pub pending_count:usize,

	/// Value of the corruption flag.
	pub is_corrupted:bool,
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
	Indexing::{
		State::CreateState::Contract::FileIndex::{ContractFileIndex as FileIndexBody, FileIndexRow as FileIndex},
		Watch,
	},
	Result,
	dev_log,
};
