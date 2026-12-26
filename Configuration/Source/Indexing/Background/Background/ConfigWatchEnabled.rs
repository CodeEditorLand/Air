/// Return `Indexing.Enabled` from the application configuration.
pub fn Fn(context:&BackgroundIndexerContext) -> bool {

	context
		.app_state
		.Configuration
		.try_read()
		.map(|Config| Config.Indexing.Enabled)
		.unwrap_or(false)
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
