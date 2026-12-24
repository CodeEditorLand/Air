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

/// Snapshot of the watcher's running, pending and corruption state.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Whether a watcher is stored on the context.
	pub is_running:bool,

	/// Number of debounced changes waiting to be processed.
	pub pending_count:usize,

	/// Value of the corruption flag.
	pub is_corrupted:bool,
}
