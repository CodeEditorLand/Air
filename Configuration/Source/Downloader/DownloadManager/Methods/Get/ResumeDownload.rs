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
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct as AppState;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::Downloader::RateLimit::Struct as TokenBucket;
use crate::Downloader::Type::DownloadConfig::Struct as DownloadConfig;
use crate::Downloader::Type::DownloadPriority::Enum as DownloadPriority;
use crate::Downloader::Type::DownloadResult::Struct as DownloadResult;
use crate::Downloader::Type::DownloadState::Enum as DownloadState;
use crate::Downloader::Type::DownloadStatistics::Struct as DownloadStatistics;
use crate::Downloader::Type::DownloadStatus::Struct as DownloadStatus;
use crate::Downloader::Type::ProgressCallback::Type as ProgressCallback;
use crate::Downloader::Type::QueuedDownload::Struct as QueuedDownload;
use crate::Downloader::DownloadManager::Struct;
