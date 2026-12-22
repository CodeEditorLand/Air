//! # LibraryAir::Indexing::Background: watcher and re-index tasks
//!
//! ## Contract
//!
//! - `BackgroundIndexerContext`: shared state for the watcher and re-index
//!   tasks: application state, file index, corruption flag, watcher slot,
//!   five-permit indexing semaphore and debounced event handler.
//! - `BackgroundIndexerContext::new(<AppState>, <FileIndex>) -> Self`: builds
//!   the context with a clear corruption flag, empty watcher slot, fresh
//!   debounce handler and five semaphore permits.
//! - `StartFileWatcher(&BackgroundIndexerContext, <Paths>) -> Result<()>`:
//!   creates a recursive watcher over the existing paths that pass
//!   `Watch::ValidateWatchPath`; events for paths passing
//!   `Watch::ShouldWatchPath` are queued in the debounced handler and skipped
//!   while the corruption flag is set.
//! - `StartDebounceProcessor(<Context>) -> JoinHandle<()>`: spawns a task that
//!   drains debounced changes every 100 ms with a 500 ms age cutoff, pausing
//!   five seconds while the corruption flag is set.
//! - `StartBackgroundTasks(<Context>) -> Result<JoinHandle<()>>`: spawns the
//!   periodic re-index task at `UpdateIntervalMinutes`.
//! - `StartAll(<Context>, <WatchPaths>) -> Result<(Option<JoinHandle<()>>,
//!   Option<JoinHandle<()>>)>`: starts the watcher and debounce processor when
//!   indexing is enabled, plus the periodic task; failures are logged and
//!   reported as `None` handles.
//! - `StopFileWatcher(&BackgroundIndexerContext)`: takes and drops the stored
//!   watcher.
//! - `StopAll(&BackgroundIndexerContext)`: logs the background-task stop and
//!   drops the watcher.
//! - `GetWatcherStatus(&BackgroundIndexerContext) -> WatcherStatus`: running
//!   flag, pending debounced count and corruption flag.
//! - Refuses background tasks when indexing is disabled: `StartBackgroundTasks`
//!   returns `AirError::Configuration` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `StopBackgroundTasks` only logs; it does not cancel the spawned tasks.
//!   Dropping a `JoinHandle` detaches a task rather than aborting it.
//! - `StartFileWatcher` silently skips paths that do not exist and logs and
//!   skips paths `ValidateWatchPath` rejects; only watcher creation and watch
//!   registration failures are returned as errors.
//! - `StartAll` logs watcher and background-task failures and still returns
//!   `Ok` with `None` handles.
//! - `ConfigWatchEnabled` reads `Indexing.Enabled`; there is no separate
//!   watcher toggle.
//! - The corruption flag is never set to `true` anywhere in Air, so the
//!   corruption-skip paths are dormant.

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
	Indexing::{State::CreateState::FileIndex, Watch},
	Result,
	dev_log,
};

/// Maximum number of parallel watch event processors.
const MaxWatchProcessors:usize = 5;

/// Shared state for the watcher, debounce processor and periodic re-index
/// tasks.
pub struct BackgroundIndexerContext {

	/// Shared application state.
	pub app_state:Arc<crate::ApplicationState::ApplicationState::Struct>,

	/// Shared file index behind a read-write lock.
	pub file_index:Arc<RwLock<FileIndex>>,

	/// Flag that pauses watcher and debounce work while the index is
	/// marked corrupted. A plain flag needs no lock: readers only test it.
	pub corruption_detected:Arc<AtomicBool>,

	/// Active file watcher, when one is running.
	pub file_watcher:Arc<Mutex<Option<notify::RecommendedWatcher>>>,

	/// Semaphore limiting parallel watch operations.
	pub indexing_semaphore:Arc<Semaphore>,

	/// Debounced handler that coalesces file change events.
	pub debounced_handler:Arc<Watch::DebouncedEventHandler>,
}

impl BackgroundIndexerContext {

	/// Create a context with a clear corruption flag, empty watcher slot,
	/// fresh debounce handler and five semaphore permits.
	pub fn new(
		app_state:Arc<crate::ApplicationState::ApplicationState::Struct>,

		file_index:Arc<RwLock<FileIndex>>,
	) -> Self {
		Self {
			app_state,

			corruption_detected:Arc::new(AtomicBool::new(false)),

			debounced_handler:Arc::new(Watch::DebouncedEventHandler::new()),

			file_index,

			file_watcher:Arc::new(Mutex::new(None)),

			indexing_semaphore:Arc::new(Semaphore::new(MaxWatchProcessors)),
		}
	}
}

/// Create a recursive watcher over the existing paths that pass
/// `Watch::ValidateWatchPath` and store it on the context; matching events
/// are queued in the debounced handler and skipped while the corruption flag
/// is set.
///
/// # Errors
///
/// Returns `AirError::Internal` when the watcher cannot be created, and
/// `AirError::FileSystem` when watching a validated path fails.
pub async fn StartFileWatcher(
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

/// Spawn the task that drains debounced changes every 100 ms with a 500 ms
/// age cutoff, pausing five seconds while the corruption flag is set.
pub fn StartDebounceProcessor(
	context:Arc<BackgroundIndexerContext>,
) -> JoinHandle<()> {

	tokio::spawn(async move {
		dev_log!("indexing", "[StartWatcher] Debounce processor started");

		// Process every 100ms
		let interval = Duration::from_millis(100);

		// Debounce age cutoff
		let debounce_cutoff = Duration::from_millis(500);

		loop {
			tokio::time::sleep(interval).await;

			{
				// Check corruption flag
				if context.corruption_detected.load(Ordering::Acquire) {
					dev_log!(
						"indexing",

						"warn: [StartWatcher] Index corrupted, pausing \
						 debounce processing"
					);

					tokio::time::sleep(Duration::from_secs(5)).await;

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

/// Spawn the periodic background re-index task at `UpdateIntervalMinutes`.
///
/// # Errors
///
/// Returns `AirError::Configuration` when `Indexing.Enabled` is false.
pub async fn StartBackgroundTasks(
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

/// Log that background tasks are stopping; it does not cancel the spawned
/// tasks.
pub async fn StopBackgroundTasks(_context:&BackgroundIndexerContext) {

	// Dropping a `JoinHandle` detaches a task rather than aborting it.
	dev_log!("indexing", "[StartWatcher] Stopping background tasks");
}

/// Take and drop the stored file watcher, if one is running.
pub async fn StopFileWatcher(context:&BackgroundIndexerContext) {

	match context.file_watcher.lock().await.take() {
		Some(watcher) => {
			drop(watcher);

			dev_log!("indexing", "[StartWatcher] File watcher stopped");
		},

		None => {},
	}
}

/// Loop forever, re-scanning the configured directories every
/// `UpdateIntervalMinutes` and logging failures.
async fn BackgroundTask(context:Arc<BackgroundIndexerContext>) {

	let config = context.app_state.GetConfiguration().await.Indexing.clone();

	let mut interval = tokio::time::interval(Duration::from_secs(
		config.UpdateIntervalMinutes as u64 * 60,
	));

	dev_log!(
		"indexing",

		"[StartWatcher] Background indexing configured for {} minute intervals",

		config.UpdateIntervalMinutes
	);

	loop {
		interval.tick().await;

		{
			// Check corruption flag
			if context.corruption_detected.load(Ordering::Acquire) {
				dev_log!(
					"indexing",

					"warn: [StartWatcher] Index corrupted, skipping \
					 background update"
				);

				continue;
			}

			dev_log!(
				"indexing",

				"[StartWatcher] Running periodic background index..."
			);

			// Re-index configured directories
			let directories = config.IndexDirectory.clone();

			match crate::Indexing::Scan::ScanDirectory::ScanDirectory(
				&directories,

				vec![],

				&config,

				10,
			)
			.await
			{
				Err(e) => {
					dev_log!(
						"indexing",

						"error: [StartWatcher] Background indexing failed: {}",

						e
					);
				},

				Ok(_) => {},
			}
		}
	}
}

/// Read the running flag, pending debounced change count and corruption
/// flag.
pub async fn GetWatcherStatus(
	context:&BackgroundIndexerContext,
) -> WatcherStatus {

	let is_running = context.file_watcher.lock().await.is_some();

	let pending_count = context.debounced_handler.PendingCount().await;

	WatcherStatus {
		is_corrupted:context.corruption_detected.load(Ordering::Acquire),

		is_running,

		pending_count,
	}
}

/// Snapshot of the watcher's running, pending and corruption state.
#[derive(Debug, Clone)]
pub struct WatcherStatus {

	/// Whether a watcher is stored on the context.
	pub is_running:bool,

	/// Number of debounced changes waiting to be processed.
	pub pending_count:usize,

	/// Value of the corruption flag.
	pub is_corrupted:bool,
}

/// Start the watcher and debounce processor when indexing is enabled, plus
/// the periodic task; failures are logged and reported as `None` handles.
///
/// # Errors
///
/// Never returns `Err`: watcher and background-task failures become `None`
/// handles after logging.
pub async fn StartAll(
	context:Arc<BackgroundIndexerContext>,

	watch_paths:Vec<PathBuf>,
) -> Result<(Option<JoinHandle<()>>, Option<JoinHandle<()>>)> {

	let watcher_handle = if ConfigWatchEnabled(&context) {
		match StartFileWatcher(&context, watch_paths).await {
			Ok(()) => {
				// Start debounce processor
				Some(StartDebounceProcessor(context.clone()))
			},

			Err(e) => {
				dev_log!(
					"indexing",

					"error: [StartWatcher] Failed to start file watcher: {}",

					e
				);

				None
			},
		}
	} else {
		None
	};

	Ok((
		watcher_handle,

		match StartBackgroundTasks(context.clone()).await {
			Ok(handle) => Some(handle),

			Err(e) => {
				dev_log!(
					"indexing",

					"warn: [StartWatcher] Failed to start background tasks: {}",

					e
				);

				None
			},
		},
	))
}

/// Log the background-task stop and drop the stored watcher.
pub async fn StopAll(context:&BackgroundIndexerContext) {

	StopBackgroundTasks(context).await;

	StopFileWatcher(context).await;
}

/// Return `Indexing.Enabled` from the application configuration.
fn ConfigWatchEnabled(context:&BackgroundIndexerContext) -> bool {

	context
		.app_state
		.Configuration
		.try_read()
		.map(|Config| Config.Indexing.Enabled)
		.unwrap_or(false)
}
