//! # LibraryAir::Indexing::Background::Background::BackgroundTask: re-scan the configured directories every `UpdateIntervalMinutes` and log failures until the shutdown generation observed through `shutdown` changes

/// Re-scan the configured directories every `UpdateIntervalMinutes` and log
/// failures until the shutdown generation observed through `shutdown`
/// changes.
pub async fn Fn(
	context: Arc<BackgroundIndexerContext>,

	mut shutdown: tokio::sync::watch::Receiver<u64>,
) {
	let Generation = *shutdown.borrow();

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
		tokio::select! {
			Changed = shutdown.changed() => {
				if Changed.is_err() || *shutdown.borrow() != Generation {
					dev_log!(
						"indexing",

						"[StartWatcher] Background indexing stopped"
					);

					break;
				}
			},

			_ = interval.tick() => {},
		}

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

			match crate::Indexing::Scan::ScanDirectory::Scan::ScanDirectory::Fn(
				&directories,
				vec![],
				&config,
				10,
				Vec::new(),
				0,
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
