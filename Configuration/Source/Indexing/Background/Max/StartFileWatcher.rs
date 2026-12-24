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

/// Create a recursive watcher over the existing paths that pass
/// `Watch::ValidateWatchPath` and store it on the context; matching events
/// are queued in the debounced handler and skipped while the corruption flag
/// is set.
///
/// # Errors
///
/// Returns `AirError::Internal` when the watcher cannot be created, and
/// `AirError::FileSystem` when watching a validated path fails.
pub async fn Fn(
	context:&BackgroundIndexerContext,

	paths:Vec<PathBuf>,
) -> Result<()> {
	use notify::Watcher;

	let index = context.file_index.clone();

	let corruption_flag = context.corruption_detected.clone();

	let config = context.app_state.GetConfiguration().await.Indexing.clone();

	let debounced_handler = context.debounced_handler.clone();

	// Create and start the watcher
	let mut watcher:notify::RecommendedWatcher = Watcher::new(
		move |res:std::result::Result<notify::Event, notify::Error>| {
			match res {
				Ok(event) => {
					// Check corruption flag before processing events
					if corruption_flag.load(Ordering::Acquire) {
						dev_log!(
							"indexing",
							"warn: [StartWatcher] Skipping file event - index \
							 marked as corrupted"
						);

						return;
					}

					let debounced_handler = debounced_handler.clone();

					tokio::spawn(async move {
						// Convert event to change type and add to debounced
						// handler
						match Watch::EventKindToChangeType(event.kind) {
							Some(change_type) => {
								for path in &event.paths {
									if Watch::ShouldWatchPath(
										path,
										&Watch::GetDefaultIgnoredPatterns(),
									) {
										debounced_handler
											.AddChange(
												path.clone(),
												change_type,
											)
											.await;
									}
								}
							},

							None => {},
						}
					});
				},

				Err(_) => {},
			}
		},
		notify::Config::default(),
	)
	.map_err(|e| {
		AirError::Internal(format!("Failed to create file watcher: {}", e))
	})?;

	// Watch all specified paths
	for path in &paths {
		if path.exists() {
			match Watch::ValidateWatchPath(path) {
				Ok(()) => {
					watcher
						.watch(path, notify::RecursiveMode::Recursive)
						.map_err(|e| {
							AirError::FileSystem(format!(
								"Failed to watch path {}: {}",
								path.display(),
								e
							))
						})?;

					dev_log!(
						"indexing",
						"[StartWatcher] Watching path: {}",
						path.display()
					);
				},

				Err(e) => {
					dev_log!(
						"indexing",
						"warn: [StartWatcher] Skipping invalid watch path {}: \
						 {}",
						path.display(),
						e
					);
				},
			}
		}
	}

	*context.file_watcher.lock().await = Some(watcher);

	dev_log!(
		"indexing",
		"[StartWatcher] File watcher started successfully for {} paths",
		paths.len()
	);

	Ok(())
}
