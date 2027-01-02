//! # LibraryAir::Downloader::Type::DownloadConfig::ImplDefault: `Default` for `DownloadConfiguration`

impl Default for DownloadConfiguration {
	fn default() -> Self {
		Self {
			ChunkSize: 1024 * 1024,

			MaxFileSize: None,

			MaxRetries: 3,

			TimeoutSecs: 300,

			ValidateDiskSpace: true,

			checksum: String::new(),

			destination: String::new(),

			priority: DownloadPriority::Normal,

			url: String::new(),
		}
	}
}

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Downloader::Type::{
	DownloadConfig::{
		DownloadConfiguration as DownloadConfig,
		DownloadConfiguration,
	},
	DownloadPriority::TypeDownloadPriority as DownloadPriority,
};
