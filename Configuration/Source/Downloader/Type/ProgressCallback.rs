//! # LibraryAir::Downloader::Type::ProgressCallback: type alias for progress callbacks registered with a download

/// Type alias for progress callbacks registered with a download.
pub type TypeProgressCallback = Arc<dyn Fn(DownloadStatus) + Send + Sync>;

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Downloader::Type::DownloadStatus::TypeDownloadStatus as DownloadStatus;
