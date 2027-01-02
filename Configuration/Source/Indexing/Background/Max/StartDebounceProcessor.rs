//! # LibraryAir::Indexing::Background::Max::StartDebounceProcessor: spawn the task that ticks the shared debounced-change coalescer every 100 ms (entries become ready 500 ms after their latest change), pausing five seconds while the corruption flag is set

/// Spawn the task that ticks the shared debounced-change coalescer every
/// 100 ms (entries become ready 500 ms after their latest change), pausing
/// five seconds while the corruption flag is set. The task exits when the
/// context's shutdown generation changes.
pub fn Fn(context: Arc<BackgroundIndexerContext>) -> JoinHandle<()> {
	let mut shutdown = context.shutdown.subscribe();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let Generation = *shutdown.borrow();

			dev_log!("indexing", "[StartWatcher] Debounce processor started");

			// Process every 100ms
			let interval = Duration::from_millis(100);

			loop {
				tokio::select! {
					Changed = shutdown.changed() => {
						if Changed.is_err()

							|| *shutdown.borrow() != Generation
						{
							dev_log!(
								"indexing",

								"[StartWatcher] Debounce processor stopped"
							);

							break;
						}
					},

					_ = tokio::time::sleep(interval) => {},
				}

				{
					// Check corruption flag
					if context.corruption_detected.load(Ordering::Acquire) {
						dev_log!(
							"indexing",
							"warn: [StartWatcher] Index corrupted, pausing \
						 debounce processing"
						);

						tokio::select! {
							Changed = shutdown.changed() => {
								if Changed.is_err()

									|| *shutdown.borrow() != Generation
								{
									dev_log!(
										"indexing",

										"[StartWatcher] Debounce \
										 processor stopped"
									);

									break;
								}
							},

							_ = tokio::time::sleep(Duration::from_secs(5)) => {},
						}

						continue;
					}

					// Process pending changes
					let config = context
						.app_state
						.GetConfiguration()
						.await
						.Indexing
						.clone();

					match context
						.debounced_handler
						.ProcessPendingChanges(&context.file_index, &config)
						.await
					{
						Ok(changes) => {
							if !changes.is_empty() {
								dev_log!(
									"indexing",
									"[StartWatcher] Processed {} debounced changes",
									changes.len()
								);
							}
						},
						Err(e) => {
							dev_log!(
								"indexing",
								"error: [StartWatcher] Failed to process pending \
							 changes: {}",
								e
							);
						},
					}
				}
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime")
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
