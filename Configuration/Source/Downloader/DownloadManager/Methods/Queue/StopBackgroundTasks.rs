impl Struct {

	/// Cancel every `Downloading` download, abort the background loop started
	/// by `StartBackgroundTasks` and mark the `downloader` service `Stopped`.
	pub async fn StopBackgroundTasks(&self) {
		dev_log!("update", "[DownloadManager] Stopping background tasks");

		if let Some(Handle) = self.BackgroundTask.write().await.take() {
			Handle.abort();

			dev_log!("update", "[DownloadManager] Background loop aborted");
		}

		// Cancel all active downloads - collect IDs first
		let ids_to_cancel:Vec<String> = {
			let mut IDs = Vec::new();

			let _ = self.ActiveDownloads.scan::<String, ()>(.., |id, s| {
				if matches!(s.status, DownloadState::Downloading) {
					IDs.push(id.clone());
				}

				std::ops::ControlFlow::Continue(())
			});

			IDs
		};

		// Now cancel downloads without holding the read lock
		for id in ids_to_cancel {
			let _ = self.CancelDownload(&id).await;
		}

		// Stop service status
		let _ = self
			.AppState
			.UpdateServiceStatus(
				"downloader",

				crate::ApplicationState::ServiceStatus::Enum::Stopped,
			)
			.await;
	}
}

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
	time::{Duration, Instant},
};

use bbtree::BBTreeMap;

use serde::{Deserialize, Serialize};

use tokio::sync::{RwLock, Semaphore};

use crate::{
	AirError,
	ApplicationState::ApplicationState::Struct as AppState,
	Configuration::ConfigurationManager,
	Downloader::{
		DownloadManager::Struct,
		RateLimit::Struct as TokenBucket,
		Type::{
			DownloadConfig::Struct as DownloadConfig,
			DownloadPriority::Enum as DownloadPriority,
			DownloadResult::Struct as DownloadResult,
			DownloadState::Enum as DownloadState,
			DownloadStatistics::Struct as DownloadStatistics,
			DownloadStatus::Struct as DownloadStatus,
			ProgressCallback::Type as ProgressCallback,
			QueuedDownload::Struct as QueuedDownload,
		},
	},
	Result,
	Utility,
	dev_log,
};
