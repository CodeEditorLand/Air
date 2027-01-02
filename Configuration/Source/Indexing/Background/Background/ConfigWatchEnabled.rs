//! # LibraryAir::Indexing::Background::Background::ConfigWatchEnabled: return `Indexing.Enabled` from the application configuration

/// Return `Indexing.Enabled` from the application configuration.
pub fn Fn(context: &BackgroundIndexerContext) -> bool {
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
