impl Struct {
	/// Walk up from `path` until the device id changes and return that
	/// directory; on Windows return the drive root and on other targets
	/// return `path`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when `path` cannot be canonicalised or
	/// its metadata cannot be read. `canonicalize` requires `path` to exist.
	pub fn FindMountPoint(&self, path:&Path) -> Result<PathBuf> {
		#[cfg(unix)]
		{
			let mut current = path.canonicalize().map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to canonicalize path: {}",
					e
				))
			})?;

			loop {
				if current.as_os_str().is_empty() || current == Path::new("/") {
					return Ok(PathBuf::from("/"));
				}

				let metadata = std::fs::metadata(&current).map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to get metadata: {}",
						e
					))
				})?;

				// Check if device ID changes (indicates mount point)
				#[cfg(unix)]
				let CurrentDevice = {
					use std::os::unix::fs::MetadataExt;

					metadata.dev()
				};

				#[cfg(not(unix))]
				// Dummy value for non-unix systems
				let CurrentDevice = 0u64;

				let parent = current.parent();

				match parent {
					Some(parent_path) => {
						let ParentMetadata = std::fs::metadata(parent_path)
							.map_err(|e| {
								AirError::FileSystem(format!(
									"Failed to get parent metadata: {}",
									e
								))
							})?;

						#[cfg(unix)]
						let ParentDevice = {
							use std::os::unix::fs::MetadataExt;

							ParentMetadata.dev()
						};

						#[cfg(not(unix))]
						// Dummy value for non-unix systems
						let ParentDevice = 0u64;

						if ParentDevice != CurrentDevice {
							return Ok(current);
						}
					},

					None => {
						return Ok(current);
					},
				}

				current.pop();
			}
		}

		#[cfg(windows)]
		{
			// Windows: Get drive letter
			let PathStr = path.to_string_lossy();

			if PathStr.len() >= 3 && PathStr.chars().nth(1) == Some(':') {
				return Ok(PathBuf::from(&PathStr[..3]));
			}

			Ok(PathBuf::from("C:\\"))
		}

		#[cfg(not(any(unix, windows)))]
		{
			Ok(path.to_path_buf())
		}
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
