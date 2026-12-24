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

/// Return `Indexing.Enabled` from the application configuration.
pub fn Fn(context:&BackgroundIndexerContext) -> bool {
	context
		.app_state
		.Configuration
		.try_read()
		.map(|Config| Config.Indexing.Enabled)
		.unwrap_or(false)
}
