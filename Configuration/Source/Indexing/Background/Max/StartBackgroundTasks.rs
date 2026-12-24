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
use crate::Indexing::Background::Background::BackgroundTask::Fn as BackgroundTask;

/// Spawn the periodic background re-index task at `UpdateIntervalMinutes`.
///
/// # Errors
///
/// Returns `AirError::Configuration` when `Indexing.Enabled` is false.
pub async fn Fn(
	context:Arc<BackgroundIndexerContext>,
) -> Result<tokio::task::JoinHandle<()>> {
	if !context.app_state.GetConfiguration().await.Indexing.Enabled {
		dev_log!(
			"indexing",
			"[StartWatcher] Background indexing disabled in configuration"
		);

		return Err(AirError::Configuration(
			"Background indexing is disabled".to_string(),
		));
	}

	dev_log!("indexing", "[StartWatcher] Background tasks started");

	Ok(tokio::spawn(BackgroundTask(context)))
}
