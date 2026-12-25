/// Type alias for progress callbacks registered with a download.
pub type Type = Arc<dyn Fn(DownloadStatus) + Send + Sync>;

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Downloader::Type::DownloadStatus::Struct as DownloadStatus;
