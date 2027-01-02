//! # LibraryAir::Indexing::Background::Max::StartBackgroundTasks: spawn the periodic background re-index task at `UpdateIntervalMinutes`

/// Spawn the periodic background re-index task at `UpdateIntervalMinutes`.
/// The task exits when the context's shutdown generation changes.
///
/// # Errors
///
/// Returns `AirError::Configuration` when `Indexing.Enabled` is false.
pub async fn Fn(
	context: Arc<BackgroundIndexerContext>,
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

	let shutdown = context.shutdown.subscribe();

	Ok(Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		BackgroundTask(context, shutdown),
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime"))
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
		Background::{
			Background::BackgroundTask::Fn as BackgroundTask,
			Max::BackgroundIndexerContext::MaxBackgroundIndexerContext as BackgroundIndexerContext,
		},
		State::CreateState::Contract::FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		Watch,
	},
	Result,
	dev_log,
};
