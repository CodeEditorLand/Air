impl Struct {

	/// Set a `Paused` download to `Resuming` and then `Downloading`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when `DownloadID` is unknown or not
	/// `Paused`.
	pub async fn ResumeDownload(&self, DownloadID:&str) -> Result<()> {
		match self.GetDownloadStatus(DownloadID).await {
			Some(status) => {
				if status.status == DownloadState::Paused {
					self.UpdateDownloadStatus(
						DownloadID,

						DownloadState::Resuming,

						None,

						None,
					)
					.await?;

					// The download loop handles the actual resume
					self.UpdateDownloadStatus(
						DownloadID,

						DownloadState::Downloading,

						None,

						None,
					)
					.await?;

					dev_log!(
						"update",

						"[DownloadManager] Download resumed [ID: {}]",

						DownloadID
					);
				} else {
					return Err(AirError::Network(
						"Can only resume paused downloads".to_string(),
					));
				}
			},

			None => {
				return Err(AirError::Network(
					"Download not found".to_string(),
				));
			},
		}

		Ok(())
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
