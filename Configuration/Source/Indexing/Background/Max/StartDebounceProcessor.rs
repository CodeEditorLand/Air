/// Spawn the task that drains debounced changes every 100 ms with a 500 ms
/// age cutoff, pausing five seconds while the corruption flag is set. The
/// task exits when the context's shutdown generation changes.
pub fn Fn(context:Arc<BackgroundIndexerContext>) -> JoinHandle<()> {
	let mut shutdown = context.shutdown.subscribe();

	tokio::spawn(async move {
		let Generation = *shutdown.borrow();

		dev_log!("indexing", "[StartWatcher] Debounce processor started");

		// Process every 100ms
		let interval = Duration::from_millis(100);

		// Debounce age cutoff
		let debounce_cutoff = Duration::from_millis(500);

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
				let config =
					context.app_state.GetConfiguration().await.Indexing.clone();

				match context
					.debounced_handler
					.ProcessPendingChanges(
						debounce_cutoff,
						&context.file_index,
						&config,
					)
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
	})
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
